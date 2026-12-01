//! The root view: the sign-in screens until Claude Code is signed in, then the shell, with a
//! row of tiles that each hold one session's conversation area.

use std::sync::Arc;

use mr_core::{Screen, SessionKey};
use rune::{
    ClipboardContent, Cx, El, HelpLook, Key, KeyEvent, PhysicalKeyCode, TextStyle, Tx, col, el,
};

use crate::appearance::Appearance;
use crate::glue::{self, Ui};
use crate::theme::{self, Look};

pub(crate) mod appearance;
mod chips;
mod choices;
mod conversation;
mod deleted;
mod drag;
mod field;
pub(crate) mod folder;
mod input;
mod items;
mod panel;
mod quit;
mod requests;
mod resting;
mod shell;
mod sidebar;
mod signin;
mod tasks;
mod tiles;
mod viewer;
mod width;

pub(crate) use chips::chip_key;
pub(crate) use conversation::conversation_key;
pub(crate) use input::is_escape;
pub(crate) use items::row_key;
pub(crate) use quit::is_quit_key;
#[cfg(test)]
pub(crate) use tiles::{ROW, tile_key};

/// The width of the keyboard focus ring a theme colours, and how far outside its element it is
/// drawn: the kit's own buttons' ring.
const FOCUS_RING: (f32, f32) = (2.0, 2.5);

/// The type of Rune's own tooltips, for 13-point text (`HelpLook::system`).
pub(crate) const HELP_FONT: TextStyle = TextStyle::new(12.0, 400.0).lh(16.0);

pub fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    debug_assert!(
        !ui.appearance.is_stand_in(),
        "the view reads the appearance data"
    );
    let look = &ui.appearance.look(cx.system_dark());
    // For the tray's dot, which is told between frames.
    ui.system_dark.set(cx.system_dark());
    wear(look, cx);
    let mut layer: Vec<El> = Vec::new();
    let base = match ui.app.screen {
        Screen::Main => {
            // The one place the conversation area reads which sessions are in tiles: `pane`
            // and everything under it draw the session they are given. Other views read the
            // focused one: `on_key` below (Escape stops the focused session's turn) and, in
            // `folder`, `pick` (where the picker starts), `start` (whether a new session was
            // shown, to focus its box) and `floating_error` (whether a session is on screen).
            let main = tiles::row(ui, cx, look, &mut layer);
            let shell = shell::shell(ui, look, main);
            sidebar::menu(ui, cx, look, &mut layer);
            folder::menu(ui, cx, look, &mut layer);
            folder::floating_error(ui, cx, look, &mut layer);
            sidebar::rename_watch(ui, &mut layer);
            tiles::focus_watch(ui, &mut layer);
            drag::overlay(ui, look, &mut layer);
            shell
        }
        Screen::Checking | Screen::SignedOut | Screen::NotInstalled => signin::screen(ui, look),
    };
    quit::question(ui, look, &mut layer);
    deleted::question(ui, look, &mut layer);
    viewer::layer(ui, cx, look, &mut layer);
    // The app's own root, under the kit's: what a screenshot's tree is checked for.
    let base = el().key("mr-root").child(base.w_full().h_full());
    rune_kit::root(base, layer).on_paste_content(paste)
}

/// What a window's view sets from `look` on every run: the keyboard focus ring the theme
/// colours, which a run that sets none leaves as the toolkit's own, and Rune's tooltips, whose
/// text grows with the window's; at 13 points the toolkit's own tooltip is left as it is.
pub(crate) fn wear<S: 'static>(look: &Look, cx: &mut Cx<S>) {
    if let Some(focus) = look.focus {
        cx.focus_ring(FOCUS_RING.0, FOCUS_RING.1, focus);
    }
    if theme::scale(look) != 1.0 {
        let font = theme::scaled_font(HELP_FONT, look.ty.ui.size);
        cx.help_look(HelpLook::system(look.dark).font(font));
    }
}

/// A paste no text field took, heard when none has the keyboard: on the main screen files, else
/// an image also beside text, go to the focused tile's session as chips
/// ([`input::pasted_outside`]). Text does nothing.
fn paste(ui: &mut Ui, content: &ClipboardContent, tx: &mut Tx) {
    if ui.app.screen != Screen::Main {
        return;
    }
    if let Some(key) = ui.app.focused() {
        input::pasted_outside(ui, tx, key, content);
    }
}

/// The conversation area for one session: its conversation, and below it its input box, whose
/// pickers put their lists in `layer`, both in the column whose width the user drags. While the
/// app asks before joining this session where another app may have it open, the card that asks
/// sits between the two.
///
/// Nothing of the area is drawn outside it: not over the tile's header, not over a tile below.
/// In a tile too short for all of it, the conversation gives up its height first, then:
/// - Without the card, the box keeps to the bottom of the tile and what does not fit is cut off
///   at the top of the area: the task list over the box, from its top, then the choice box
///   under the list, then the box's top padding, then the queued message, then the chips, and
///   its text and bottom row last. The text grows only as far as the tile allows
///   (`input::lines_for`), so they stay whole, but for a line under the box, or a question or
///   a row of choices, that wraps: each is counted as one line, and a long one can push the
///   cut into the text.
/// - With the card, the session takes no message, so the box is of no use and the card is what
///   the user needs: the area keeps to its top, right under the header, and what does not fit
///   is cut off at the bottom, which is the box, from its lines under it upwards. In a tile
///   narrower than about 420 points the card's buttons wrap, and in a short one they can be cut
///   too.
fn pane(ui: &Ui, cx: &mut Cx<Ui>, look: &Arc<Look>, key: SessionKey, layer: &mut Vec<El>) -> El {
    let width = width::current(ui, cx, key);
    let card = resting::elsewhere(ui, key, look, width);
    let content = col().w_full().grow(1.0).min_h(0.0).clip_soft(0.0);
    let content = if card.is_some() {
        content
    } else {
        content.justify_end()
    };
    let content = content
        .child(conversation::conversation(ui, look, key, width))
        .children(card)
        .child(input::input(ui, look, key, layer, width));
    width::column(ui, cx, look, key, content)
}

/// `AppSpec::on_key`, for keys no focused text field took: Ctrl+Q quits, or asks first
/// ([`glue::ask_quit`]), on every screen and also while the question shows, where it changes
/// nothing, and while a question about deleting shows or a picture is open large, which it puts
/// away; Ctrl+Shift+0 puts the side shown back in its built-in theme, or with the Appearance
/// screen open the theme chosen there ([`Appearance::back_to_built_in`]), which the Appearance
/// window then draws, once per press, on every screen and also while one of these shows, so a
/// theme that cannot be read never stands in the way; while any of them shows no other key is
/// taken here ([`overlay_open`]). Else on
/// the main screen Ctrl+comma opens the Appearance window, or brings it to the front, once per
/// press ([`appearance::open`]). Else the kit's sidebar shortcut shows and hides the
/// sidebar; on the main screen, Ctrl+Alt+B shows and hides the right panel once per press, Ctrl+N
/// asks for a new session's folder, and Ctrl+Shift+N for one to the side, F6 and Shift+F6 move to
/// the next and the previous tile, and Ctrl+W closes the focused one, once per press, the last
/// three unless a picker's list or a menu is open (a text field leaves all of them alone);
/// Ctrl+Shift+PageUp and Ctrl+Shift+PageDown move the focused tile one place along the row, and
/// Ctrl+Alt+PageUp and Ctrl+Alt+PageDown up or down in a column, also held, on the same terms, and
/// are taken on the main screen even when nothing moves; and Escape shuts the folder menu when it
/// is open, or else stops the focused tile's running turn (a focused text area catches its own
/// Escape, which never gets here). With neither, Escape is left alone. An open picker or menu, and
/// the field a name is edited in, take Escape before this. Ctrl+N and Ctrl+Shift+N keep a name
/// being edited first; F6 keeps it as the field loses the keyboard, and Ctrl+W drops it with the
/// tile whose header it was edited in. While a sidebar row or a tile's header is dragged, the drag
/// takes them first ([`drag_key`]).
pub fn on_key(ui: &mut Ui, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if quit::is_quit_key(ev) {
        glue::ask_quit(ui, tx);
        return true;
    }
    if is_built_in_key(ev, tx.physical_key()) {
        if !tx.key_repeat() {
            tx.instant();
            Appearance::back_to_built_in(ui, ui.system_dark.get());
            ui.redraw_appearance_window();
        }
        return true;
    }
    if overlay_open(ui) {
        return false;
    }
    if appearance::is_open_key(ev) {
        if ui.app.screen != Screen::Main {
            return false;
        }
        if !tx.key_repeat() {
            appearance::open(ui, tx);
        }
        return true;
    }
    if shell::is_sidebar_toggle(ev) {
        ui.sidebar.toggle();
        return true;
    }
    if shell::is_panel_toggle(ev) {
        if ui.app.screen != Screen::Main {
            return false;
        }
        if !tx.key_repeat() {
            panel::toggle(ui);
        }
        return true;
    }
    if ui.drag.is_some() {
        return drag_key(ui, ev);
    }
    if folder::is_new_session_key(ev) {
        if ui.app.screen == Screen::Main && !tx.key_repeat() {
            // The folder picker leaves the field where it is: the name is kept first, before
            // the new session can take the place of the one renamed in its header.
            glue::end_rename(ui, true);
            folder::ask(ui, tx, None, false);
        }
        return true;
    }
    if folder::is_side_session_key(ev) {
        if ui.app.screen == Screen::Main && !tx.key_repeat() && !list_open(ui) {
            glue::end_rename(ui, true);
            folder::ask(ui, tx, None, true);
        }
        return true;
    }
    if let Some(step) = tiles::tile_step(ev) {
        return ui.app.screen == Screen::Main && (list_open(ui) || tiles::step_focus(ui, tx, step));
    }
    if let Some(step) = tiles::move_step(ev) {
        if ui.app.screen != Screen::Main {
            return false;
        }
        if !list_open(ui) {
            tiles::step_move(ui, tx, step);
        }
        return true;
    }
    if let Some(step) = tiles::stack_step(ev) {
        if ui.app.screen != Screen::Main {
            return false;
        }
        if !list_open(ui) {
            tiles::step_stack(ui, tx, step);
        }
        return true;
    }
    if tiles::is_close_key(ev)
        && ui.app.screen == Screen::Main
        && let Some(key) = ui.app.focused()
    {
        if !tx.key_repeat() && !list_open(ui) {
            glue::close_tile(ui, tx, key);
        }
        return true;
    }
    if input::is_escape(ev) && ui.folder_menu.is_some() {
        folder::close(ui);
        return true;
    }
    input::is_escape(ev)
        && ui
            .app
            .focused()
            .is_some_and(|key| input::stop_turn(ui, key))
}

/// Ctrl+Shift+0 (Cmd+Shift+0 on macOS), the way back to the built-in theme. With Shift held
/// the key types another character on many layouts (`)` on a US one), so the key's place is
/// matched as well as the `0`: `physical` is the key the event came from, when it is known.
pub(crate) fn is_built_in_key(ev: &KeyEvent, physical: Option<PhysicalKeyCode>) -> bool {
    let m = ev.mods;
    let zero = ev.is_command('0')
        || (matches!(ev.key, Key::Command(_)) && physical == Some(PhysicalKeyCode::Digit0));
    zero && m.shift && !m.alt && !(cfg!(target_os = "macos") && m.ctrl)
}

/// A key while a sidebar row or a tile's header is dragged (ruling R8): Escape ends the drag
/// and does nothing else, also when Rune cannot cancel it itself because the pressed row has
/// left the list; the window's other keys (Ctrl+N, Ctrl+Shift+N, F6, Shift+F6, Ctrl+W and the
/// four that move a tile) wait. True when the key was one of these.
fn drag_key(ui: &mut Ui, ev: &KeyEvent) -> bool {
    if input::is_escape(ev) {
        ui.drag = None;
        return true;
    }
    folder::is_new_session_key(ev)
        || folder::is_side_session_key(ev)
        || tiles::tile_step(ev).is_some()
        || tiles::move_step(ev).is_some()
        || tiles::stack_step(ev).is_some()
        || tiles::is_close_key(ev)
}

/// Something lies over the whole window that holds every key but Ctrl+Q: the question whether
/// to quit, a question about deleting, or a picture open large. Escape and Return go on to it.
/// What the Appearance window shows, its question about deleting a theme with it, is in a
/// window of its own and holds none of this window's keys.
fn overlay_open(ui: &Ui) -> bool {
    ui.quit_ask || ui.delete_ask.is_some() || ui.viewing.is_some()
}

/// A picker's list or a menu of this window is open. It holds the keyboard until it shuts:
/// Ctrl+Shift+N, F6 and Ctrl+W wait.
fn list_open(ui: &Ui) -> bool {
    ui.side_menu.is_some()
        || ui.folder_menu.is_some()
        || ui.views.values().any(|view| view.open_picker.is_some())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use mr_agent::{
        Question, QuestionOption, RequestId, SessionEvent, ToolCallId, ToolDetail, ToolOutcome,
        UserRequest, UserRequestKind,
    };
    use mr_core::{ItemId, Place, SessionKey};
    use rune::{Key, KeyEvent, Mods, PhysicalKeyCode, Runtime};

    use super::{conversation, is_built_in_key};
    use crate::appearance::{Choice, Host};
    use crate::glue::{self, Picker, Ui};
    use crate::testkit;

    /// What the input box's field shows.
    fn input_text(rt: &Runtime<Ui>) -> String {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.path.ends_with("mr-input/scroll/input"))
            .and_then(|e| e.text)
            .unwrap_or_default()
    }

    /// A finished reply `text` in `key`'s session.
    fn reply(rt: &mut Runtime<Ui>, key: SessionKey, text: &str) {
        testkit::emit_to(rt, key, SessionEvent::TextDelta(text.into()));
        testkit::emit_to(rt, key, SessionEvent::BlockFinished);
    }

    /// The id of the last item of `key`'s session.
    fn last_id(rt: &Runtime<Ui>, key: SessionKey) -> ItemId {
        let entry = rt.state.app.sessions.get(key).unwrap();
        entry.session.conversation.items().last().unwrap().id
    }

    #[test]
    fn each_session_keeps_its_own_draft() {
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        testkit::show(&mut rt, a);
        testkit::type_text(&mut rt, "abc");
        assert_eq!(input_text(&rt), "abc");
        testkit::show(&mut rt, b);
        assert_eq!(input_text(&rt), "", "the box is empty");
        testkit::type_text(&mut rt, "xyz");
        testkit::show(&mut rt, a);
        assert_eq!(input_text(&rt), "abc");
        assert_eq!(glue::view_of(&rt.state, a).draft.text, "abc");
        assert_eq!(glue::view_of(&rt.state, b).draft.text, "xyz");
    }

    /// Whether a visible text of the conversation on screen contains `part`. The sidebar's rows
    /// show every session's title, which may be its first message.
    fn in_conversation(rt: &Runtime<Ui>, part: &str) -> bool {
        rt.elements()
            .into_iter()
            .filter(|e| !e.exiting && e.visible[2] > 0.0 && e.visible[3] > 0.0)
            .filter(|e| e.path.contains("/mr-conversation-"))
            .filter_map(|e| e.text)
            .any(|t| t.contains(part))
    }

    #[test]
    fn switching_never_shows_the_other_sessions_rows() {
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        reply(&mut rt, a, "The reply in a");
        reply(&mut rt, b, "The reply in b");
        assert_eq!(last_id(&rt, a), last_id(&rt, b), "the same item id in both");
        // Twice, so the second round meets the rows the first one memoised.
        for _ in 0..2 {
            testkit::show(&mut rt, b);
            assert!(testkit::has_text(&rt, "The reply in b"));
            assert!(!testkit::has_text(&rt, "The reply in a"));
            assert!(in_conversation(&rt, "Open /home/alex/b"));
            assert!(!in_conversation(&rt, "Open /home/alex/a"));
            testkit::show(&mut rt, a);
            assert!(testkit::has_text(&rt, "The reply in a"));
            assert!(!testkit::has_text(&rt, "The reply in b"));
            assert!(!in_conversation(&rt, "Open /home/alex/b"));
        }
    }

    /// A finished `ls` in `key`'s session.
    fn listing(rt: &mut Runtime<Ui>, key: SessionKey) {
        testkit::emit_to(
            rt,
            key,
            SessionEvent::ToolStarted {
                id: ToolCallId("c1".into()),
                name: "Bash".into(),
                detail: ToolDetail::Command {
                    command: "ls".into(),
                },
            },
        );
        testkit::emit_to(
            rt,
            key,
            SessionEvent::ToolFinished {
                id: ToolCallId("c1".into()),
                outcome: ToolOutcome::Ok {
                    output: "notes.txt\n".into(),
                },
            },
        );
    }

    #[test]
    fn opened_rows_belong_to_their_session() {
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        listing(&mut rt, a);
        listing(&mut rt, b);
        let id = last_id(&rt, a);
        assert_eq!(id, last_id(&rt, b));
        let details = format!("mr-details-{}", id.0);
        testkit::show(&mut rt, a);
        testkit::click(&mut rt, &format!("mr-toggle-{}", id.0));
        rt.settle_all();
        testkit::step(&mut rt);
        assert!(rt.find(&details).is_some(), "opened in a");
        testkit::show(&mut rt, b);
        rt.settle_all();
        testkit::step(&mut rt);
        assert!(rt.find(&details).is_none(), "closed in b");
        assert!(glue::view_of(&rt.state, b).toggled.is_empty());
        testkit::show(&mut rt, a);
        rt.settle_all();
        testkit::step(&mut rt);
        assert!(rt.find(&details).is_some(), "still open in a");
    }

    /// Claude asks `key`'s session which colour, as request q1.
    fn ask_colour(rt: &mut Runtime<Ui>, key: SessionKey) {
        let option = |label: &str| QuestionOption {
            label: label.into(),
            description: None,
        };
        testkit::emit_to(
            rt,
            key,
            SessionEvent::NeedsUser(UserRequest {
                id: RequestId("q1".into()),
                kind: UserRequestKind::Question {
                    questions: vec![Question {
                        header: None,
                        prompt: "Which colour?".into(),
                        options: vec![option("Red"), option("Blue")],
                        multi_select: false,
                    }],
                },
            }),
        );
    }

    #[test]
    fn a_question_draft_belongs_to_its_session() {
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        ask_colour(&mut rt, a);
        ask_colour(&mut rt, b);
        let q1 = RequestId("q1".into());
        testkit::show(&mut rt, a);
        testkit::click(&mut rt, "mr-option-q1-0-0");
        assert!(rt.find("mr-chosen-q1-0-0").is_some(), "Red, in a");
        testkit::show(&mut rt, b);
        assert!(rt.find("mr-chosen-q1-0-0").is_none(), "nothing chosen in b");
        // An event for b goes through the glue while a's request still waits, hidden.
        reply(&mut rt, b, "Take your time");
        let kept = &glue::view_of(&rt.state, a).answers[&q1];
        assert_eq!(kept[0].chosen, vec!["Red".to_string()], "a's draft is kept");
        testkit::show(&mut rt, a);
        assert!(rt.find("mr-chosen-q1-0-0").is_some(), "Red, in a again");
    }

    #[test]
    fn events_for_a_hidden_session_do_not_draw() {
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        testkit::show(&mut rt, a);
        reply(&mut rt, a, "The reply in a");
        listing(&mut rt, a);
        rt.settle_all();
        testkit::step(&mut rt);
        let built = conversation::row_builds(a);
        testkit::emit_to(&mut rt, b, SessionEvent::TurnStarted);
        testkit::emit_to(&mut rt, b, SessionEvent::TextDelta("Streaming in b".into()));
        testkit::emit_to(&mut rt, b, SessionEvent::TextDelta(", and on".into()));
        assert!(!testkit::has_text(&rt, "Streaming in b"));
        assert!(testkit::has_text(&rt, "The reply in a"));
        assert_eq!(
            conversation::row_builds(a),
            built,
            "a's rows are not built again"
        );
    }

    #[test]
    fn a_session_shown_again_keeps_its_place_and_a_new_one_starts_at_its_end() {
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        for n in 1..=200 {
            let delta = SessionEvent::TextDelta(format!("Line {n} of a"));
            crate::demo::emit_to(&rt.state, a, delta);
            crate::demo::emit_to(&rt.state, a, SessionEvent::BlockFinished);
        }
        testkit::step(&mut rt);
        rt.settle_all();
        testkit::step(&mut rt);
        let scroll = format!("mr-conversation-{}", a.0);
        assert_eq!(rt.scroll_at_bottom(&scroll), Some(true));
        let (x, y) = rt.find(&scroll).unwrap();
        for _ in 0..5 {
            rt.wheel(x, y, 600.0);
            testkit::step(&mut rt);
        }
        assert_eq!(rt.scroll_at_bottom(&scroll), Some(false));
        let seen: Vec<String> = testkit::texts(&rt)
            .into_iter()
            .filter(|t| t.ends_with(" of a"))
            .collect();
        assert!(!seen.is_empty() && !seen.contains(&"Line 200 of a".to_string()));
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        reply(&mut rt, b, "The reply in b");
        let b_scroll = format!("mr-conversation-{}", b.0);
        assert_eq!(
            rt.scroll_at_bottom(&b_scroll),
            Some(true),
            "b starts at its end"
        );
        testkit::show(&mut rt, a);
        testkit::step(&mut rt);
        assert_eq!(
            rt.scroll_at_bottom(&scroll),
            Some(false),
            "a keeps its place"
        );
        assert!(rt.find("mr-jump-latest").is_some());
        let first = &seen[0];
        assert!(testkit::has_text(&rt, first), "{first} is on screen again");
        assert!(!testkit::has_text(&rt, "Line 200 of a"));
    }

    #[test]
    fn a_session_shown_without_focus_leaves_the_focus_where_it_is() {
        let input_focused = |rt: &Runtime<Ui>| {
            rt.elements()
                .iter()
                .any(|e| e.focused && e.path.contains("/mr-input/"))
        };
        let mut rt = testkit::window("empty");
        let a = testkit::add_session(&mut rt, "/home/alex/a");
        assert!(
            glue::view_of(&rt.state, a).draft.focused,
            "a new session's box"
        );
        let b = testkit::add_session(&mut rt, "/home/alex/b");
        assert!(input_focused(&rt));
        assert!(
            !glue::view_of(&rt.state, a).draft.focused,
            "a, left, is not"
        );
        // The focus goes elsewhere, as to the sidebar's list.
        rt.update(|_, tx| tx.blur());
        testkit::step(&mut rt);
        assert!(!input_focused(&rt));
        rt.update(|ui, tx| glue::show(ui, tx, a, Place::Focused, false));
        testkit::step(&mut rt);
        assert_eq!(testkit::focused(&rt), Some(a));
        assert!(!input_focused(&rt));
        assert!(!glue::view_of(&rt.state, a).draft.focused);
        testkit::show(&mut rt, b);
        assert!(input_focused(&rt), "shown by a click");
        assert!(glue::view_of(&rt.state, b).draft.focused);
    }

    #[test]
    fn a_click_on_the_focused_tile_of_a_ready_session_clears_it() {
        let mut rt = testkit::window("empty");
        let key = testkit::focused(&rt).unwrap();
        let ready = |rt: &mut Runtime<Ui>| {
            rt.state.app.sessions.get_mut(key).unwrap().unseen = true;
            rt.invalidate();
            testkit::step(rt);
            assert_eq!(testkit::focused(rt), Some(key));
        };
        let unseen = |rt: &Runtime<Ui>| rt.state.app.sessions.get(key).unwrap().unseen;
        // On its title bar, and on its conversation.
        for inner in [
            "mr-tile-header".to_owned(),
            conversation::conversation_key(key),
        ] {
            ready(&mut rt);
            testkit::click(&mut rt, &testkit::tile(key, &inner));
            assert!(!unseen(&rt), "{inner}");
        }
    }

    #[test]
    fn ctrl_shift_0_is_known_also_where_shift_makes_the_key_type_another_character() {
        let zero = Some(PhysicalKeyCode::Digit0);
        let at = |key: Key, mods: Mods| KeyEvent { key, mods };
        let ctrl_shift = testkit::ctrl_shift();
        assert!(is_built_in_key(&at(Key::Command('0'), ctrl_shift), None));
        // A US layout types `)` with Shift held.
        assert!(is_built_in_key(&at(Key::Command(')'), ctrl_shift), zero));
        assert!(!is_built_in_key(&at(Key::Command(')'), ctrl_shift), None));
        assert!(!is_built_in_key(
            &at(Key::Command('0'), testkit::ctrl()),
            zero
        ));
        let shift = Mods {
            shift: true,
            ..Mods::default()
        };
        assert!(!is_built_in_key(&at(Key::Text(")".into()), shift), zero));
        let alt = Mods {
            alt: true,
            ..ctrl_shift
        };
        assert!(!is_built_in_key(&at(Key::Command('0'), alt), zero));
    }

    #[test]
    fn ctrl_shift_n_asks_for_a_session_to_the_side() {
        let dir = tempfile::tempdir().unwrap();
        let notes = dir.path().join("notes");
        std::fs::create_dir(&notes).unwrap();
        let mut rt = testkit::window_sized("conversation", (1800.0, 900.0));
        let old = testkit::focused(&rt).expect("the scene's session");
        rt.state.app.recent_folders = vec![notes.clone()];
        let ctrl_shift_n = |rt: &mut Runtime<Ui>| {
            testkit::press_with(rt, Key::Command('n'), testkit::ctrl_shift());
            testkit::step(rt);
        };
        // While a picker's list is open it waits, as F6 and Ctrl+W do.
        testkit::shown_view_mut(&mut rt).open_picker = Some(Picker::Mode);
        rt.invalidate();
        testkit::step(&mut rt);
        ctrl_shift_n(&mut rt);
        assert_eq!(rt.state.folder_menu, None);
        assert!(!rt.state.folder_side);
        testkit::shown_view_mut(&mut rt).open_picker = None;
        rt.invalidate();
        testkit::step(&mut rt);
        // From the input box, where the user types.
        testkit::click(&mut rt, &testkit::tile(old, "mr-input"));
        assert!(glue::view_of(&rt.state, old).draft.focused);
        ctrl_shift_n(&mut rt);
        assert_eq!(rt.state.folder_menu, Some(None), "the folder menu");
        assert!(rt.state.folder_side, "for a session to the side");
        testkit::click(&mut rt, "mr-folder-item0");
        testkit::step(&mut rt);
        let new = testkit::focused(&rt).expect("the new session");
        assert_ne!(new, old);
        assert_eq!(testkit::tile_keys(&rt), [old, new]);
        assert!(!rt.state.folder_side);
        assert!(glue::view_of(&rt.state, new).draft.focused, "its box");
        assert!(
            !glue::view_of(&rt.state, old).draft.focused,
            "not the old one's"
        );
    }

    /// Gives the window text of `size` points and lets it settle.
    fn text_size<S: Host + 'static>(rt: &mut Runtime<S>, size: f32) {
        rt.update(|state, _tx| state.parts().0.settings.text_size = size);
        rt.settle_all();
        testkit::step(rt);
    }

    /// The height of the kit's Regular button whatever its text (`push_metrics` in
    /// `crates/rune-kit/src/actions.rs` in the Rune checkout).
    const KIT_BUTTON: f32 = 24.0;

    /// Each text inside an element whose key starts with one of `parts` that does not lie within
    /// the element it is in; panics when a part has no text in sight, so that what is checked is
    /// there. The label of a kit's button may stand out of it above and below by what the kit's
    /// fixed height costs, half of what the line of the window's text is taller than
    /// [`KIT_BUTTON`] (a quarter point at 16), and by no more.
    fn texts_outside<S: Host + 'static>(rt: &Runtime<S>, parts: &[&str]) -> Vec<String> {
        let line = rt.state.appearance().look(true).ty.ui.line_px();
        let button_slack = ((line - KIT_BUTTON) / 2.0).max(0.0);
        let elements = rt.elements();
        let under = |path: &str, part: &str| path.split('/').any(|key| key.starts_with(part));
        let mut found = vec![false; parts.len()];
        let mut outside = Vec::new();
        for e in elements.iter().filter(|e| !e.exiting && e.text.is_some()) {
            let Some(i) = parts.iter().position(|part| under(&e.path, part)) else {
                continue;
            };
            found[i] = true;
            let parent = &elements[e.parent.expect("a text lies in something")];
            let label = e.key.as_deref() == Some("label") && parent.role == "button";
            let slack = if label { button_slack } else { 0.0 } + 0.01;
            let ([x, y, w, h], [px, py, pw, ph]) = (e.rect, parent.rect);
            let within = x >= px - 0.01
                && y >= py - slack
                && x + w <= px + pw + 0.01
                && y + h <= py + ph + slack;
            if !within {
                outside.push(format!("{} {:?} in {:?}", e.path, e.rect, parent.rect));
            }
        }
        for (part, found) in parts.iter().zip(found) {
            assert!(found, "no text of {part}");
        }
        outside
    }

    #[test]
    fn no_text_is_taller_than_its_row_at_any_size() {
        use mr_core::theme::{Base, BuiltIn};

        use crate::theme;
        use crate::view::field;
        let none = Vec::<String>::new();
        let scenes: [(&str, &[&str]); 3] = [
            // The task list open, the tool lines and the line of a thought, and the sidebar.
            (
                "tasks",
                &[
                    "mr-tasks-",
                    "mr-toggle-",
                    "mr-line-",
                    "mr-row-",
                    "mr-group-",
                ],
            ),
            ("choices", &["mr-choices-"]),
            // Coloured tile bars and sidebar rows.
            ("colours", &["mr-tile-header", "mr-row-"]),
        ];
        // The Appearance window, on a theme of the user's so that its first line shows.
        let screen = [
            "mr-appearance-head",
            "mr-appearance-themes-heading",
            "mr-theme-row-",
            "mr-appearance-text-heading",
            "mr-font-",
            "mr-text-size",
            "mr-colors-heading",
            "mr-colors-group-",
            "mr-color-",
        ];
        for size in 12..=16 {
            let size = size as f32;
            let look = theme::look(Base::Dark, BuiltIn::Slate.resolved(), size);
            for (scene, parts) in scenes {
                let wide = if scene == "colours" {
                    (1800.0, 900.0)
                } else {
                    (1200.0, 800.0)
                };
                let mut rt = testkit::window_sized(scene, wide);
                text_size(&mut rt, size);
                assert!(Arc::ptr_eq(&rt.state.appearance.look(true), &look), "worn");
                assert_eq!(texts_outside(&rt, parts), none, "{scene} at {size}");
            }
            let mut rt = testkit::appearance_window("appearance-theme");
            text_size(&mut rt, size);
            let harbour = Choice::User("harbour".into());
            assert_eq!(
                rt.state.appearance.screen.as_ref().unwrap().selected,
                harbour
            );
            assert_eq!(rt.state.appearance.look(true).ty.ui.size, size, "worn");
            assert_eq!(texts_outside(&rt, &screen), none, "the screen at {size}");
            // A settled request's line.
            let mut rt = testkit::window("permission");
            text_size(&mut rt, size);
            testkit::click(&mut rt, "mr-allow-r1");
            rt.settle_all();
            testkit::step(&mut rt);
            assert_eq!(texts_outside(&rt, &["mr-request-r1"]), none, "at {size}");
            // The field's lines, three of them typed.
            let key = testkit::focused(&rt).unwrap();
            testkit::click(&mut rt, &testkit::tile(key, "mr-input"));
            for (n, words) in ["one", "two", "three"].into_iter().enumerate() {
                if n > 0 {
                    let shift = Mods {
                        shift: true,
                        ..Mods::default()
                    };
                    testkit::press_with(&mut rt, Key::Enter, shift);
                }
                testkit::type_text(&mut rt, words);
            }
            rt.settle_all();
            testkit::step(&mut rt);
            let line = field::line_height(&look);
            assert!(line >= look.ty.ui.size, "{line} at {size}");
            let text = testkit::rect(&rt, &testkit::tile(key, "mr-input")).unwrap();
            assert!(
                (text[3] - (3.0 * line + 2.0 * field::PAD)).abs() < 0.5,
                "{text:?} at {size}"
            );
            // A tile of the least height with a choice box is held at every size by
            // `input`'s `a_tile_of_the_least_height_with_a_choice_box_holds_it_at_every_size`.
        }
    }
}
