//! Where the appearance data rests between turns. The main window and the Appearance window
//! share one `Appearance` and one settings file: during a window's turn they are in that
//! window's state, between turns in one slot of the UI thread, and each state holds a stand-in
//! ([`Appearance::stand_in`], `Prefs::memory`). Both apps give [`enter`] and [`leave`] to
//! `App::turn_scope`, which runs them around every turn of a window that can reach its state.

use std::cell::RefCell;

use rune::prefs::Prefs;

use super::{Appearance, Host};

thread_local! {
    /// The appearance and the settings file, while no window's turn holds them.
    static SLOT: RefCell<Option<(Appearance, Prefs)>> = const { RefCell::new(None) };
}

/// A turn of `host`'s window begins: the data comes into its state when it rests in the slot.
/// On an empty slot nothing changes: the state keeps what it holds, as the main window's does
/// until its first turn ends.
pub fn enter(host: &mut impl Host) {
    let Some((appearance, prefs)) = SLOT.with_borrow_mut(Option::take) else {
        return;
    };
    debug_assert!(
        host.appearance().is_stand_in(),
        "the data is in the slot and in a state at once"
    );
    let (held, held_prefs) = host.parts();
    *held = appearance;
    *held_prefs = prefs;
}

/// The turn of `host`'s window ends: the data goes back into the slot, and the state holds the
/// stand-ins. A state that holds the stand-ins already puts nothing there, so the data is never
/// lost to one.
pub fn leave(host: &mut impl Host) {
    if host.appearance().is_stand_in() {
        return;
    }
    let (held, held_prefs) = host.parts();
    let appearance = std::mem::replace(held, Appearance::stand_in());
    let prefs = std::mem::replace(held_prefs, Prefs::memory());
    SLOT.with_borrow_mut(|slot| *slot = Some((appearance, prefs)));
}

#[cfg(test)]
mod tests {
    use mr_core::theme::Theme;
    use mr_core::theme::color::Rgba;
    use mr_core::theme::keys::Key;

    use super::{enter, leave};
    use crate::appearance::{Appearance, Choice, Stored};
    use crate::appearance_window::{AppearanceWindow, Link};
    use crate::demo;
    use crate::glue::Ui;

    fn harbour() -> Choice {
        Choice::User("harbour".into())
    }

    /// The demo's window state with Harbour among its themes and a value in its settings file.
    fn ui_with_harbour() -> Ui {
        let mut ui = demo::ui();
        let theme = Theme::parse(demo::HARBOUR, "harbour").unwrap();
        ui.appearance.themes.push(Stored {
            stem: "harbour".into(),
            theme,
        });
        ui.prefs.set("probe", &7).unwrap();
        ui
    }

    #[test]
    fn the_data_moves_into_the_state_whose_turn_it_is_and_back() {
        let mut ui = ui_with_harbour();
        let mut window = AppearanceWindow::new(Link::none());
        leave(&mut ui);
        assert!(
            ui.appearance.themes.is_empty(),
            "the main window holds the stand-in"
        );
        assert!(ui.appearance.is_stand_in());
        assert_eq!(ui.prefs.get::<i32>("probe"), None);
        enter(&mut window);
        assert!(
            window.appearance.theme(&harbour()).is_some(),
            "the window holds it"
        );
        assert_eq!(window.prefs.get::<i32>("probe"), Some(7));
        let red = Rgba::parse("#ff0000");
        Appearance::set_color(&mut window, "harbour", Key::Accent, red);
        leave(&mut window);
        assert!(window.appearance.themes.is_empty());
        enter(&mut ui);
        let theme = ui
            .appearance
            .theme(&harbour())
            .expect("back in the main window");
        assert_eq!(theme.get(Key::Accent), red, "with the window's change");
        assert_eq!(ui.prefs.get::<i32>("probe"), Some(7));
        // An enter on an empty slot changes nothing.
        enter(&mut window);
        assert!(window.appearance.is_stand_in());
        enter(&mut ui);
        assert_eq!(
            ui.appearance.theme(&harbour()).unwrap().get(Key::Accent),
            red
        );
    }

    #[test]
    fn a_state_that_never_left_keeps_its_data() {
        let mut ui = ui_with_harbour();
        enter(&mut ui);
        enter(&mut ui);
        assert!(ui.appearance.theme(&harbour()).is_some());
        assert!(!ui.appearance.is_stand_in());
        assert_eq!(ui.prefs.get::<i32>("probe"), Some(7));
    }

    #[test]
    fn a_stand_in_never_takes_the_place_of_the_data() {
        let mut ui = ui_with_harbour();
        let mut window = AppearanceWindow::new(Link::none());
        // The window's turn before the main window ever left: it has nothing to put back.
        enter(&mut window);
        leave(&mut window);
        enter(&mut ui);
        assert!(
            ui.appearance.theme(&harbour()).is_some(),
            "the main window keeps it"
        );
        leave(&mut ui);
        enter(&mut window);
        assert!(window.appearance.theme(&harbour()).is_some());
    }
}
