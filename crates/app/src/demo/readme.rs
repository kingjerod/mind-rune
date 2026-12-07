//! The scenes the README's screenshots are taken from: the window as Jerod would have it, in
//! the folders "Project Fish", "Research" and "website", with Opus 5.5 and Fable 5.2 at high
//! effort. `scripts/readme-screenshots.sh` takes them.
//!
//! They also open as a live window, to be recorded:
//! `cargo run -p mindrune -- --demo --scene readme-four`. Every stored session opens with a
//! short conversation, a session started there is on Opus 5.5 at high effort, and the working
//! tile stays at work for an hour. Group names and moves are kept in memory only.

use super::*;

/// The home folder of the README's scenes.
const HOME: &str = "/home/jerod";

/// The folders of the README's scenes, which name their groups.
const FISH: &str = "/home/jerod/Project Fish";
const RESEARCH: &str = "/home/jerod/Research";
const WEBSITE: &str = "/home/jerod/website";

/// A stored session listed in the sidebar.
struct Stored {
    id: &'static str,
    folder: &'static str,
    title: &'static str,
    /// How many days before the demo's clock it was last active.
    days: i64,
    /// Its conversation, shown when it is opened: the user's message and Claude's reply.
    message: &'static str,
    reply: &'static str,
}

const STORED: &[Stored] = &[
    Stored {
        id: "readme-sql",
        folder: WEBSITE,
        title: "Optimize SQL queries",
        days: 1,
        message: "The order history query takes four seconds. Can you make it faster?",
        reply: "It read the whole orders table. An index on the customer and the date brings it \
                down to 12 milliseconds; it is in migrations/0042_orders_index.sql.",
    },
    Stored {
        id: "readme-survey",
        folder: FISH,
        title: "Cleaning the survey data",
        days: 2,
        message: "Drop the duplicate rows from the spring survey",
        reply: "There were 38, all from one tablet that uploaded twice. The cleaned file is \
                data/spring_survey_clean.csv, with 1,204 rows.",
    },
    Stored {
        id: "readme-form",
        folder: WEBSITE,
        title: "Fixing the contact form",
        days: 3,
        message: "The contact form sends nothing when the message has an emoji",
        reply: "The form sent its text as Latin-1. It sends UTF-8 now, and a test covers a \
                message with an emoji.",
    },
    Stored {
        id: "readme-tides",
        folder: RESEARCH,
        title: "Comparing tide models",
        days: 4,
        message: "Which tide model fits the harbour gauge best?",
        reply: "The harmonic model with 37 constituents: it is 4 cm off the gauge on average, \
                half as far as the simpler one.",
    },
    Stored {
        id: "readme-search",
        folder: WEBSITE,
        title: "Adding a search box",
        days: 6,
        message: "Add a search box to the product list",
        reply: "Done: it filters the list as you type, by name and by tag, and the search is \
                kept in the address, so a link opens it.",
    },
];

/// The user's first message in "Project Fish", and the title Claude gives the session.
const FOLDER_MESSAGE: &str = "What is in this folder?";
const FOLDER_TITLE: &str = "Listing the folder";

/// The finished session in "Research": the user's message, Claude's reply and the title.
const PAPERS_MESSAGE: &str = "Summarise the three tide papers";
const PAPERS_REPLY: &str = "All three find spring tides rising by about a centimetre a decade. \
                            The second measured it over the longest span, forty years.";
const PAPERS_TITLE: &str = "Summarising the tide papers";

/// The full ids of the two models the README's sessions wear.
const OPUS: &str = "claude-opus-5-5";
const FABLE: &str = "claude-fable-5-2";

/// The models every README session offers, both taking three effort levels. A session starts
/// on the first.
fn models() -> Vec<ModelOption> {
    let option = |id: &str, name: &str, resolved: &str| ModelOption {
        id: id.into(),
        name: name.into(),
        resolved: resolved.into(),
        stands_for: None,
        auto_mode: true,
        effort_levels: vec!["low".into(), "medium".into(), "high".into()],
    };
    vec![
        option("opus", "Opus 5.5", OPUS),
        option("fable", "Fable 5.2", FABLE),
    ]
}

/// Puts `key`'s session on Fable 5.2, at the high effort it started at, as the picker would
/// show it.
fn on_fable(ui: &mut Ui, key: SessionKey) {
    let mut entry = ui.app.sessions.get_mut(key).expect("the session is open");
    entry.session.model = Some(FABLE.into());
}

/// A started session in "Project Fish" with nothing said yet, signed in as Jerod, with the
/// stored sessions listed and the usage answered. Every session offers [`models`] and starts
/// on Opus 5.5 at high effort.
fn fresh(ui: &mut Ui) {
    replace(ui, ui_as("Jerod", HOME, Some(FISH), Prefs::memory()));
    fake(ui).set_models(models(), "high");
    let stored = STORED
        .iter()
        .map(|stored| StoredSession {
            id: SessionId(stored.id.into()),
            folder: stored.folder.into(),
            title: stored.title.into(),
            last_active_unix: NOW_UNIX - stored.days * DAY,
        })
        .collect();
    fake(ui).set_sessions(stored);
    for stored in STORED {
        let user = HistoryItem::User {
            text: stored.message.into(),
            image_count: 0,
            files: Vec::new(),
            images: Vec::new(),
            stored: None,
        };
        let history = StoredHistory {
            items: vec![user, HistoryItem::AssistantText(stored.reply.into())],
            model: Some(OPUS.into()),
            effort: Some("high".into()),
            ..StoredHistory::default()
        };
        fake(ui).set_history(&SessionId(stored.id.into()), history);
    }
    start(ui);
    pump_until(ui, "an idle session and the listing", |ui| {
        ui.focused_session().is_some_and(|s| s.phase == Phase::Idle) && ui.app.listed_all
    });
    usage(ui, 0.37, 0.10);
}

/// The three tiles of [`tiles`], all on Opus 5.5: "Project Fish"'s finished conversation,
/// focused; "Research"'s turn, finished out of sight; and "website"'s permission request.
/// Returns their keys in that order.
fn three_tiles(ui: &mut Ui) -> [SessionKey; 3] {
    fresh(ui);
    fake(ui).reply(vec![
        FakeStep::at(0.0, SessionEvent::TurnStarted),
        FakeStep::at(0.0, SessionEvent::TextDelta(REPLY.into())),
        FakeStep::at(0.0, SessionEvent::BlockFinished),
        FakeStep::at(0.0, finished()),
    ]);
    say(ui, FOLDER_MESSAGE, FOLDER_TITLE);
    pump_until(ui, "the finished reply", |ui| {
        ui.focused_session()
            .is_some_and(|s| s.phase == Phase::Idle && s.conversation.items().len() == 2)
    });
    let first = ui.app.focused().expect("the first tile is focused");
    let reading = vec![
        FakeStep::at(0.0, SessionEvent::TurnStarted),
        FakeStep::at(README_TURN, SessionEvent::TextDelta(PAPERS_REPLY.into())),
        FakeStep::at(README_TURN, SessionEvent::BlockFinished),
        FakeStep::at(README_TURN, finished()),
    ];
    live_at(
        ui,
        Place::Side,
        RESEARCH,
        PAPERS_MESSAGE,
        PAPERS_TITLE,
        reading,
    );
    let reads = ui.app.focused().expect("the second tile is focused");
    live_at(
        ui,
        Place::Side,
        WEBSITE,
        PERMISSION_MESSAGE,
        PERMISSION_TITLE,
        asking_turn(),
    );
    let asks = ui.app.focused().expect("the third tile is focused");
    focus_tile(ui, first);
    pump(ui, README_TURN);
    pump_until(ui, "the middle tile's turn finished out of sight", |ui| {
        ui.app
            .sessions
            .get(reads)
            .is_some_and(|entry| entry.mark() == Mark::Finished)
    });
    [first, reads, asks]
}

/// Puts the last two of `keys` on Fable 5.2, leaving the first on Opus 5.5.
fn wear_all(ui: &mut Ui, [_, reads, asks]: [SessionKey; 3]) {
    on_fable(ui, reads);
    on_fable(ui, asks);
}

/// Three tiles side by side, for a window of 1,800 by 900: "Project Fish"'s finished
/// conversation on Opus 5.5, focused; "Research"'s turn on Fable 5.2, finished; and "website"'s
/// permission request on Fable 5.2, waiting.
pub(super) fn tiles(ui: &mut Ui) {
    let keys = three_tiles(ui);
    wear_all(ui, keys);
}

/// [`tiles`], for a window of 1,800 by 900, with the first tile gone on with a turn that
/// changed four files and the right panel open on it.
pub(super) fn panel(ui: &mut Ui) {
    let keys = three_tiles(ui);
    changed_four_files(ui, keys[0], FISH, "/home/jerod/notes/parser.md");
    wear_all(ui, keys);
}

/// The fourth session of [`four`], in "website": the user's message, the title Claude gives it,
/// and the query its turn runs.
const ORDERS_MESSAGE: &str = "Find out why the order page is slow";
const ORDERS_TITLE: &str = "Profiling the order page";
const ORDERS_QUERY: &str = "psql shop -f queries/recent_orders.sql";

/// How long the fourth session's turn goes on, in seconds: an hour, so a recording of the live
/// window never sees it end.
const ORDERS_FOR: f32 = 3600.0;

/// Four tiles, for a window of 1,800 by 900: [`tiles`]'s three, with a fourth session in
/// "website" under the third, at work: a query run and a thought going on. The first two are
/// full height, the last two half height each, on top of each other. The first tile is focused.
pub(super) fn four(ui: &mut Ui) {
    let [first, reads, asks] = three_tiles(ui);
    let working = vec![
        FakeStep::at(0.0, SessionEvent::TurnStarted),
        FakeStep::at(
            0.0,
            tool(
                "c1",
                "Bash",
                ToolDetail::Command {
                    command: ORDERS_QUERY.into(),
                },
            ),
        ),
        FakeStep::at(
            0.0,
            done("c1", "Seq Scan on orders  (cost=0.00..48210.00 rows=12)"),
        ),
        FakeStep::at(0.0, SessionEvent::ThinkingStarted),
        FakeStep::at(ORDERS_FOR, SessionEvent::BlockFinished),
        FakeStep::at(ORDERS_FOR, finished()),
    ];
    live_at(
        ui,
        Place::Below(asks),
        WEBSITE,
        ORDERS_MESSAGE,
        ORDERS_TITLE,
        working,
    );
    focus_tile(ui, first);
    wear_all(ui, [first, reads, asks]);
}

/// [`four`], with plain Dark chosen for the dark side in place of Slate.
pub(super) fn four_plain_dark(ui: &mut Ui) {
    four(ui);
    Appearance::use_theme(ui, &appearance::Choice::BuiltIn(BuiltIn::Dark));
}

/// The `tasks` scene's turn in "Project Fish", on Opus 5.5.
pub(super) fn tasks(ui: &mut Ui) {
    fresh(ui);
    tasks_turn(ui);
}

#[cfg(test)]
mod tests {
    use mr_core::{GroupId, Phase};
    use rune::{Key, Runtime};

    use super::{FABLE, FISH, OPUS, ORDERS_TITLE, RESEARCH, STORED, models};
    use crate::glue::Ui;
    use crate::testkit::{self, group_of, row_key, titled};

    /// The four tiles, as a recording opens them at 1,800 by 900.
    fn four() -> Runtime<Ui> {
        testkit::window_sized("readme-four", (1800.0, 900.0))
    }

    #[test]
    fn every_stored_session_opens_with_its_conversation() {
        let mut rt = four();
        for stored in STORED {
            let key = titled(&rt, stored.title);
            testkit::click(&mut rt, &row_key(key));
            for _ in 0..20 {
                if testkit::has_text(&rt, stored.reply) {
                    break;
                }
                testkit::step(&mut rt);
            }
            assert_eq!(testkit::focused(&rt), Some(key), "{}", stored.title);
            assert!(testkit::has_text(&rt, stored.message), "{}", stored.title);
            assert!(testkit::has_text(&rt, stored.reply), "{}", stored.title);
        }
    }

    #[test]
    fn sessions_start_on_opus_at_high_effort_and_two_wear_fable() {
        let rt = four();
        let wears = |title: &str| {
            let entry = rt.state.app.sessions.get(titled(&rt, title)).unwrap();
            let session = &entry.session;
            assert_eq!(session.models, models(), "{title}");
            (
                session.model.clone().unwrap(),
                session.effort.clone().unwrap(),
            )
        };
        let high = |model: &str| (model.to_string(), "high".to_string());
        assert_eq!(wears(super::FOLDER_TITLE), high(OPUS));
        assert_eq!(wears(super::PAPERS_TITLE), high(FABLE));
        assert_eq!(wears(crate::demo::PERMISSION_TITLE), high(FABLE));
        // Started by the fake, as a session started in the live window is.
        assert_eq!(wears(ORDERS_TITLE), high(OPUS));
    }

    #[test]
    fn the_working_tile_is_still_at_work_after_ten_minutes() {
        let mut ui = crate::demo::ui();
        super::four(&mut ui);
        crate::demo::pump(&mut ui, 600.0);
        let key = ui
            .app
            .sessions
            .iter()
            .find(|entry| entry.session.title.as_deref() == Some(ORDERS_TITLE))
            .map(|entry| entry.key)
            .unwrap();
        let entry = ui.app.sessions.get(key).unwrap();
        assert_eq!(entry.session.phase, Phase::Working);
    }

    #[test]
    fn a_row_moves_to_another_group_and_a_group_takes_a_new_name() {
        let mut rt = four();
        let sql = titled(&rt, "Optimize SQL queries");
        let fish = GroupId::Folder(FISH.into());
        let header = format!("mr-group-{}", fish.key_text());
        let to = testkit::find(&rt, &header).unwrap();
        testkit::drag_row(&mut rt, sql, to);
        assert_eq!(group_of(&rt, sql), fish);
        // Renamed from its header's menu, as a person would.
        let research = GroupId::Folder(RESEARCH.into());
        rt.settle_all();
        let (x, y) = testkit::find(&rt, &format!("mr-group-{}", research.key_text())).unwrap();
        rt.pointer_move(x, y);
        rt.secondary_down(x, y);
        rt.secondary_up(x, y);
        testkit::step(&mut rt);
        testkit::click(&mut rt, "mr-side-menu-item1");
        testkit::step(&mut rt);
        testkit::type_text(&mut rt, "Tides");
        testkit::press(&mut rt, Key::Enter);
        testkit::step(&mut rt);
        assert!(testkit::has_text(&rt, "Tides"));
        assert_eq!(testkit::group_named(&rt, "Tides"), research);
    }
}
