//! The Appearance window: the Appearance screen in a window of its own, opened from the main
//! window ("Appearance" at the sidebar's foot, Ctrl+comma), which the user can move beside the
//! main window. The main window stays whole and shows each change at once: the two windows'
//! states hold the one appearance data in turn (`appearance::shared`), and after every change
//! made here the main window is woken ([`Link::wake`]). Closing the window hides it and keeps
//! its state for the run. The fonts the computer has, which its font lists show, are read the
//! first time it opens in a run ([`read_fonts`]).

use std::cell::Cell;
#[cfg(test)]
use std::cell::RefCell;
use std::sync::OnceLock;

use rune::prefs::Prefs;
use rune::{App, AppHandle, AppSpec, Cx, El, HelpLook, KeyEvent, Tx, WindowHandle, WindowSpec};
use rune_kit::ComboboxState;

use crate::appearance::fonts::{self, Fonts};
use crate::appearance::{Appearance, Font, Host, shared};
use crate::glue::{self, Ui};
use crate::theme::{self, Look};
use crate::view::appearance::Looks;
use crate::{demo, view};

/// The window's key among the app's windows: `--window appearance` takes it in a headless run.
pub const KEY: &str = "appearance";

/// The window's size as it first opens, in points.
pub const SIZE: (f32, f32) = (440.0, 720.0);

/// The smallest the user can make it.
pub const MIN_SIZE: (f32, f32) = (380.0, 420.0);

/// The Appearance window's state.
pub struct AppearanceWindow {
    /// The appearance data during this window's turn, a stand-in between turns.
    pub appearance: Appearance,
    /// The settings file the appearance is written into, as `appearance`.
    pub prefs: Prefs,
    /// The main window, woken after each change made here.
    pub main: Link<Ui>,
    /// Whether the system was dark when the window last drew: what its handlers, which have no
    /// `Cx`, choose the side shown by. Dark until it first draws.
    pub system_dark: Cell<bool>,
    /// The fonts the computer has, for the font lists: the window's own, never saved.
    pub fonts: Fonts,
    /// The lists of the text's font and of the code's, in the order of [`Font::ALL`]: open or
    /// shut, what is typed in their search, the row lit.
    pub font_lists: [ComboboxState; 2],
}

impl Host for AppearanceWindow {
    fn parts(&mut self) -> (&mut Appearance, &mut Prefs) {
        (&mut self.appearance, &mut self.prefs)
    }

    fn appearance(&self) -> &Appearance {
        &self.appearance
    }
}

impl AppearanceWindow {
    /// The window's state as a run makes it: stand-ins, until its first turn brings the data in.
    pub fn new(main: Link<Ui>) -> AppearanceWindow {
        AppearanceWindow {
            appearance: Appearance::stand_in(),
            prefs: Prefs::memory(),
            main,
            system_dark: Cell::new(true),
            fonts: Fonts::NotAsked,
            font_lists: Default::default(),
        }
    }

    /// The list of `font`.
    pub fn font_list(&self, font: Font) -> &ComboboxState {
        &self.font_lists[font as usize]
    }

    /// The list of `font`, for it to change.
    pub fn font_list_mut(&mut self, font: Font) -> &mut ComboboxState {
        &mut self.font_lists[font as usize]
    }

    /// The window's own demo data, for a headless run of the window alone, where the main
    /// window's state is never made, and for its tests: the settings in memory, no themes of the
    /// user's until a scene ([`SCENES`]) brings Harbour, the demo's fonts ([`demo::fonts`]).
    pub fn demo() -> AppearanceWindow {
        let prefs = Prefs::memory();
        AppearanceWindow {
            appearance: Appearance::open(&prefs, false),
            prefs,
            fonts: demo::fonts(),
            ..AppearanceWindow::new(Link::none())
        }
    }
}

/// A scene of the window: what it does to the window's state.
pub type Scene = fn(&mut AppearanceWindow);

/// The window's scenes, on its demo data ([`AppearanceWindow::demo`]): the screen on the
/// built-in theme, on Harbour, and with the colour picker open.
pub const SCENES: &[(&str, Scene)] = &[
    ("appearance", demo::shows_built_in::<AppearanceWindow>),
    ("appearance-theme", demo::shows_harbour::<AppearanceWindow>),
    (
        "appearance-picker",
        demo::picks_a_colour::<AppearanceWindow>,
    ),
];

/// The window, for `App::window`: made only as it first opens, in the fonts `families`. A
/// headless run of the window alone shows the demo's data with `demo`, the stand-ins without.
/// In the demo the font lists show the demo's fonts, so the computer's are never read. What
/// reaches the main window is given to its state by an update before the run, so that no scene
/// can drop it.
pub fn spec(families: (&'static str, &'static str), demo: bool) -> WindowSpec<AppearanceWindow> {
    let headless = rune::is_headless();
    let app = App::new(AppSpec {
        min_size: Some(MIN_SIZE),
        scenes: SCENES,
        fonts: rune_theme_opencode::FONTS,
        families,
        on_key: Some(on_key),
        ..AppSpec::new("Appearance", SIZE, alone, view)
    })
    .init(move || {
        if !demo {
            return alone();
        }
        if !headless {
            return AppearanceWindow {
                fonts: demo::fonts(),
                ..alone()
            };
        }
        // As Rune makes the window: dark unless `--theme light` asks otherwise.
        let theme = rune::tooling::Args::parse().theme;
        demo::set_dark(theme.as_deref() != Some("light"));
        AppearanceWindow::demo()
    })
    .windowless()
    .float_on_open()
    .on_focus(focus_changed)
    .on_close(closing)
    .turn_scope(shared::enter, shared::leave);
    WindowSpec::from_app(KEY, app)
}

/// The window's state with no main window to reach.
fn alone() -> AppearanceWindow {
    AppearanceWindow::new(Link::none())
}

/// The look the window is drawn in on the system's `dark` side, whatever theme, font or size is
/// chosen, so it can always be read: the built-in look of that side at 13 points, its every text
/// style naming the bundled fonts, which the fonts chosen in the settings do not reach
/// ([`theme::bundled`]). Kept for the run.
pub fn own_look(dark: bool) -> &'static Look {
    static DARK: OnceLock<Look> = OnceLock::new();
    static LIGHT: OnceLock<Look> = OnceLock::new();
    let cell = if dark { &DARK } else { &LIGHT };
    cell.get_or_init(|| theme::bundled(dark))
}

/// The window's view: the screen, filling it, in the window's own look ([`own_look`]), and
/// what shows the chosen theme in the look the main window wears. Its tooltips are in the
/// bundled font too.
pub fn view(window: &AppearanceWindow, cx: &mut Cx<AppearanceWindow>) -> El {
    let dark = cx.system_dark();
    window.system_dark.set(dark);
    let chosen = window.appearance.look(dark);
    let looks = Looks {
        own: own_look(dark),
        chosen: &chosen,
    };
    cx.help_look(HelpLook::system(dark).font(theme::bundled_font(view::HELP_FONT)));
    let mut layer = Vec::new();
    let screen = view::appearance::screen(window, cx, looks, &mut layer);
    rune_kit::root(screen, layer)
}

/// `AppSpec::on_key`, for keys no focused text field took. Ctrl+Shift+0 is the way back, as in
/// the main window, whatever lies over the screen ([`view::appearance::way_back`]). Escape ends
/// what the screen has going on, the innermost first, or else closes the window; Ctrl+comma
/// closes it, once per press; while the question about deleting shows, these two are its own.
/// Ctrl+Q asks the main window to quit as its own Ctrl+Q does ([`quit_in_main`]). No other key
/// of the main window acts here.
pub fn on_key(window: &mut AppearanceWindow, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if view::is_built_in_key(ev, tx.physical_key()) {
        if !tx.key_repeat() {
            view::appearance::way_back(window, tx);
        }
        return true;
    }
    let asking = window
        .appearance
        .screen
        .as_ref()
        .is_some_and(|screen| screen.delete_ask);
    if view::is_escape(ev) {
        return !asking && view::appearance::escape(window, tx);
    }
    if view::appearance::is_open_key(ev) {
        if asking {
            return false;
        }
        if !tx.key_repeat() {
            view::appearance::close(window, tx);
        }
        return true;
    }
    if view::is_quit_key(ev) {
        window.main.send(quit_in_main);
        return true;
    }
    false
}

/// Ctrl+Q in the Appearance window, run in the main window's turn: what the main window's own
/// Ctrl+Q does ([`glue::ask_quit`]), so the question whether to quit, when one is due, shows
/// there, and the main window, which may be behind this one, is then brought to the front.
fn quit_in_main(ui: &mut Ui, tx: &mut Tx) {
    if glue::ask_quit(ui, tx) {
        ui.appearance_window.send(bring_main_forward);
    }
}

/// `App::on_focus`: the window got the keyboard or lost it. The main window is told in its own
/// turn ([`Link::send`]), so it keeps the app active while either window has the keyboard
/// ([`glue::appearance_focus_changed`]).
pub fn focus_changed(window: &mut AppearanceWindow, focused: bool, _tx: &mut Tx) {
    window
        .main
        .send(if focused { has_keyboard } else { lost_keyboard });
}

/// The Appearance window has the keyboard, run in the main window's turn.
fn has_keyboard(ui: &mut Ui, _tx: &mut Tx) {
    glue::appearance_focus_changed(ui, true);
}

/// The Appearance window lost the keyboard, or was shut, run in the main window's turn.
fn lost_keyboard(ui: &mut Ui, _tx: &mut Tx) {
    glue::appearance_focus_changed(ui, false);
}

/// The main window comes to the front, for the question whether to quit ([`quit_in_main`]).
fn bring_main_forward(window: &mut AppearanceWindow, _tx: &mut Tx) {
    window.main.open();
}

/// `App::on_close`, the window manager's close button or a close the window asked for: the
/// screen shuts as leaving it does ([`view::appearance::shut`]: a name and a colour being typed
/// are kept, what waits is written), its font lists shut, and the main window, woken, wears the
/// themes in use again and hears that this window has the keyboard no more, since a hidden
/// window may hear no focus change. Rune then hides the window. With the screen shut already there is
/// nothing to close: nothing is written and no window woken, so the close that Escape and
/// Ctrl+comma ask for after doing this themselves ([`view::appearance::close`]), and the hide
/// the main window asks for after shutting it ([`glue::closing`]), do it once.
pub fn closing(window: &mut AppearanceWindow, tx: &mut Tx) {
    if view::appearance::shut(window, tx) {
        shut_font_lists(window, tx);
        window.main.send(lost_keyboard);
        window.main.wake();
    }
}

/// The font lists shut, as the screen opens in the window: so one left open when the main
/// window hid it opens shut ([`view::appearance::open`]).
pub fn shut_font_lists(window: &mut AppearanceWindow, _tx: &mut Tx) {
    window.font_lists.iter_mut().for_each(ComboboxState::close);
}

/// The fonts the computer has, read the first time the window opens in a run: on a thread of
/// their own ([`fonts::read`]), then handed to the window's state through `app`, its handle,
/// and drawn at once. While they are read the lists hold the font in use. When the thread
/// cannot be started the lists stay as they would with no fonts found, empty; a panic while
/// reading gives that too ([`fonts::read`]). Later calls do nothing.
pub fn read_fonts(app: &AppHandle<AppearanceWindow>) {
    let back = app.clone();
    app.update_if(move |window, tx| {
        if window.fonts != Fonts::NotAsked {
            return false;
        }
        tx.instant();
        window.fonts = Fonts::Reading;
        let reading = std::thread::Builder::new()
            .name("mindrune-fonts".into())
            .spawn(move || {
                let names = fonts::read();
                back.update(move |window, tx| {
                    tx.instant();
                    window.fonts = Fonts::Known(names);
                });
            });
        if reading.is_err() {
            window.fonts = Fonts::Known(Vec::new());
        }
        true
    });
}

/// What a window asks of the other: to wake and draw what changed, to run a handler of its own
/// ([`Link::send`]), to come to the front, and, of the Appearance window, to hide. In a run it
/// holds the other window's handles (the main window's link both, the Appearance window's the
/// main window's `AppHandle` alone, which opens it and does not hide it); with none (a test, a
/// headless run) it asks nothing, and a test reads what was asked ([`Link::asked`],
/// [`Link::take_sent`]).
pub struct Link<S: 'static> {
    app: Option<AppHandle<S>>,
    window: Option<WindowHandle>,
    #[cfg(test)]
    asked: Cell<Asked>,
    /// The handlers sent, not yet taken by a test.
    #[cfg(test)]
    sent: RefCell<Vec<Handler<S>>>,
}

/// A handler a window sends the other ([`Link::send`]).
pub type Handler<S> = fn(&mut S, &mut Tx);

/// How many times each thing was asked of a [`Link`].
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Asked {
    pub wakes: u32,
    pub opens: u32,
    pub hides: u32,
    pub sent: u32,
    pub fonts: u32,
}

impl<S: 'static> Link<S> {
    /// No other window.
    pub fn none() -> Link<S> {
        Link {
            app: None,
            window: None,
            #[cfg(test)]
            asked: Cell::default(),
            #[cfg(test)]
            sent: RefCell::default(),
        }
    }

    /// The window of `app`, and its `window` handle when there is one.
    pub fn to(app: AppHandle<S>, window: Option<WindowHandle>) -> Link<S> {
        let mut link = Link::none();
        link.app = Some(app);
        link.window = window;
        link
    }

    /// The other window takes the change in its next frame, at once: its view runs again.
    pub fn wake(&self) {
        #[cfg(test)]
        self.tally(|asked| asked.wakes += 1);
        if let Some(app) = &self.app {
            app.update_if(|_, tx| {
                tx.instant();
                true
            });
        }
    }

    /// The other window runs `f` on its state in its next turn, as an update from it would: so
    /// a key of this window does there what the other's own key does.
    pub fn send(&self, f: Handler<S>) {
        #[cfg(test)]
        {
            self.tally(|asked| asked.sent += 1);
            self.sent.borrow_mut().push(f);
        }
        if let Some(app) = &self.app {
            app.update(f);
        }
    }

    /// The other window shows, made if it is not yet, restored, and comes to the front where
    /// the desktop allows (`WindowHandle::open`, or `AppHandle::open` without a window handle).
    pub fn open(&self) {
        #[cfg(test)]
        self.tally(|asked| asked.opens += 1);
        if let Some(window) = &self.window {
            window.open();
        } else if let Some(app) = &self.app {
            app.open();
        }
    }

    /// The other window hides, keeping its state; its close hook does not run.
    pub fn hide(&self) {
        #[cfg(test)]
        self.tally(|asked| asked.hides += 1);
        if let Some(window) = &self.window {
            window.hide();
        }
    }

    /// Whether it reaches another window.
    #[cfg(test)]
    pub fn is_linked(&self) -> bool {
        self.app.is_some() || self.window.is_some()
    }

    /// What was asked so far.
    #[cfg(test)]
    pub fn asked(&self) -> Asked {
        self.asked.get()
    }

    /// The handlers sent since the last call ([`Link::send`]), for a test to run in the other
    /// window's turn as Rune would.
    #[cfg(test)]
    pub fn take_sent(&self) -> Vec<Handler<S>> {
        self.sent.take()
    }

    #[cfg(test)]
    fn tally(&self, add: impl FnOnce(&mut Asked)) {
        let mut asked = self.asked.get();
        add(&mut asked);
        self.asked.set(asked);
    }
}

impl Link<AppearanceWindow> {
    /// The Appearance window reads the fonts the computer has, if it has not in this run
    /// ([`read_fonts`]).
    pub fn read_fonts(&self) {
        #[cfg(test)]
        self.tally(|asked| asked.fonts += 1);
        if let Some(app) = &self.app {
            read_fonts(app);
        }
    }
}

#[cfg(test)]
mod tests;
