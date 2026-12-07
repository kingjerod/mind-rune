//! A screenshot of every screen, in both themes, made by the built binary from the demo's
//! scripted scenes. Each run is headless (`--snap` opens no window) and uses `--demo`, so it
//! never reaches the real agent. The images land in `target/snap/final` for a person to look at,
//! the Appearance window's in a folder of its own there, `target/snap/final/appearance`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The scenes that make up the main window's screens: one session's, in the order it meets them,
/// then those with many sessions, the sidebar's menus, a stored session's, tiles side by side,
/// the right panel beside them, the chips of an input box, the question whether to quit, a
/// picture open large, the colours of sessions that are ready or need the user, the Deleted
/// view with its questions, a task list open and folded and a choice box, the window in a theme
/// of the user's, as it is while the Appearance window shows that theme, also with the text at
/// its largest, a conversation with plain Dark chosen for the dark side in place of Slate, and
/// the README's screenshots.
/// Each runs in the binary's own window size unless a size is given, as `--size` takes it.
const SCENES: &[(&str, Option<&str>)] = &[
    ("checking", None),
    ("signed-out", None),
    ("not-installed", None),
    ("empty", None),
    ("effort", None),
    ("limit", None),
    ("conversation", None),
    ("streaming", None),
    ("tools", None),
    ("working", None),
    ("ended", None),
    ("permission", None),
    ("permission-edit", None),
    ("question", None),
    ("plan", None),
    ("sessions", None),
    ("group-menu", None),
    ("folders", None),
    ("empty-start", None),
    ("resting", None),
    ("history-loading", None),
    ("history-failed", None),
    ("elsewhere", None),
    ("tiles", Some(WIDE)),
    ("tiles-needs-you", Some(WIDE)),
    ("tiles-drag", Some(WIDE)),
    ("tiles-stack-drag", Some(WIDE)),
    ("tiles-move", Some(WIDE)),
    ("tiles-stacked", Some(WIDE)),
    ("tile-rename", None),
    ("panel", Some(WIDE)),
    ("panel-remote", Some(WIDE)),
    ("panel-refused", Some(WIDE)),
    ("chips", None),
    ("chips-problem", None),
    ("quit-ask", None),
    ("viewer", None),
    ("viewer-failed", None),
    ("colours", Some(WIDE)),
    ("deleted", None),
    ("deleted-empty", None),
    ("delete-group-ask", None),
    ("delete-all-ask", None),
    ("tasks", None),
    // The binary's own 1,200 by 800 is the size the scene's column of two is made for: its
    // upper tile is short enough that the list starts folded.
    ("tasks-folded", None),
    ("choices", None),
    ("theme-harbour", None),
    ("theme-large", None),
    ("plain-dark", None),
    // The README's screenshots, which `scripts/readme-screenshots.sh` takes.
    ("readme-tiles", Some(WIDE)),
    ("readme-panel", Some(WIDE)),
    ("readme-tasks", None),
    ("readme-four", Some(WIDE)),
    ("readme-four-plain-dark", Some(WIDE)),
];

/// The Appearance window's scenes, taken with `--window appearance` in the window's own size:
/// the screen on the built-in theme, on a theme of the user's, and with the colour picker open.
const APPEARANCE_SCENES: &[&str] = &["appearance", "appearance-theme", "appearance-picker"];

/// The part of each Appearance window's scene that is drawn only while the screen is open: the
/// window's root is drawn with the screen shut too, so a scene that left the window empty would
/// pass on it alone. The screen's content, the buttons of a user's theme, the picker.
const OPEN_PARTS: &[(&str, &str)] = &[
    ("appearance", "mr-appearance-scroll"),
    ("appearance-theme", "mr-theme-rename"),
    ("appearance-picker", "mr-picker"),
];

/// A window of the app, as a headless run selects it.
struct Window {
    /// Its key for `--window`, or none for the main window, which a run shows unless told
    /// otherwise. A window with a key has its pictures in a folder of that name, so their names
    /// cannot clash with the main window's.
    key: Option<&'static str>,
    /// The key of the element at its root, which every picture of it must hold.
    root: &'static str,
}

/// The main window.
const MAIN: Window = Window {
    key: None,
    root: "mr-root",
};

/// The Appearance window.
const APPEARANCE: Window = Window {
    key: Some("appearance"),
    root: "mr-appearance",
};

/// The scenes whose part arrives after the first frame, with that part's key before its
/// session's number (`mr-tasks-1`): a task list and a choice box are drawn from the second
/// frame of the app's life and slide and fade in. They are taken at [`SETTLED_AT`], and the
/// part must be drawn there at rest.
const ARRIVING: &[(&str, &str)] = &[
    ("tasks", "mr-tasks-"),
    ("tasks-folded", "mr-tasks-"),
    ("choices", "mr-choices-"),
    ("readme-tasks", "mr-tasks-"),
];

/// The scenes that move after the first frame with nothing arriving, with the key of the part
/// that must then be inside the window: the Appearance window's picker scene scrolls its row into
/// view once the screen is laid out, and the picker opens by its swatch where the row then is.
/// They are taken at [`SETTLED_AT`] too.
const SCROLLED: &[(&str, &str)] = &[("appearance-picker", "mr-picker")];

/// When a scene of [`ARRIVING`] or [`SCROLLED`] is taken, in seconds, as `--at` takes it: well
/// after an arriving part has settled, about 0.3 s after it first shows, and after a scrolled
/// scene's scroll, which lands after its first frame.
const SETTLED_AT: &str = "1";

/// A window wide enough for three tiles of more than 420 points each beside the sidebar. The
/// `tiles-drag`, `tiles-stack-drag` and `tiles-move` scenes place their line or outline for
/// this size: see `WIDE_ROW` in `src/demo.rs`.
const WIDE: &str = "1800x900";

/// An image smaller than this is taken to be blank.
const MIN_IMAGE_BYTES: u64 = 2_000;

/// What Rune prints on stderr for a mistake in the view rather than a slow frame.
const VIEW_MISTAKES: &[&str] = &["duplicate sibling key", "replaced its root's key"];

#[test]
fn every_screen_in_the_dark_theme() {
    snap_every_scene("dark");
}

#[test]
fn every_screen_in_the_light_theme() {
    snap_every_scene("light");
}

fn snap_every_scene(theme: &str) {
    let out = snap_dir();
    std::fs::create_dir_all(&out).expect("the snapshot folder can be made");
    // Rune's own files (settings, caches) go to a folder of this run's, never the user's.
    let dirs_root = tempfile::tempdir().expect("a temporary folder");
    for &(scene, size) in SCENES {
        snap(&MAIN, scene, size, theme, &out, dirs_root.path());
    }
    for &scene in APPEARANCE_SCENES {
        snap(&APPEARANCE, scene, None, theme, &out, dirs_root.path());
    }
}

/// `target/snap/final`, next to the binary's own build folder.
fn snap_dir() -> PathBuf {
    let binary = Path::new(env!("CARGO_BIN_EXE_mindrune"));
    let target = binary
        .parent()
        .and_then(Path::parent)
        .expect("the binary sits in target/<profile>");
    target.join("snap").join("final")
}

fn snap(
    window: &Window,
    scene: &str,
    size: Option<&str>,
    theme: &str,
    out: &Path,
    dirs_root: &Path,
) {
    let out = match window.key {
        Some(key) => out.join(key),
        None => out.to_path_buf(),
    };
    std::fs::create_dir_all(&out).expect("the window's snapshot folder can be made");
    let image = out.join(format!("{scene}-{theme}.png"));
    let tree = out.join(format!("{scene}-{theme}.json"));
    let _ = std::fs::remove_file(&image);
    let _ = std::fs::remove_file(&tree);
    let mut command = Command::new(env!("CARGO_BIN_EXE_mindrune"));
    command
        .args(["--demo", "--scene", scene, "--theme", theme, "--snap"])
        .arg(&image)
        .arg("--tree")
        .arg(&tree)
        .env("RUNE_DIRS_ROOT", dirs_root);
    if let Some(key) = window.key {
        command.args(["--window", key]);
    }
    if let Some(size) = size {
        command.args(["--size", size]);
    }
    let arriving = ARRIVING
        .iter()
        .find(|(name, _)| *name == scene)
        .map(|&(_, part)| part);
    let scrolled = SCROLLED
        .iter()
        .find(|(name, _)| *name == scene)
        .map(|&(_, part)| part);
    if arriving.is_some() || scrolled.is_some() {
        command.args(["--at", SETTLED_AT]);
    }
    let run = command
        .output()
        .unwrap_or_else(|e| panic!("{scene} ({theme}): the binary did not start: {e}"));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(
        run.status.success(),
        "{scene} ({theme}): exited with {}; stderr:\n{stderr}",
        run.status
    );
    for mistake in VIEW_MISTAKES {
        assert!(
            !stderr.contains(mistake),
            "{scene} ({theme}): Rune warned about the view; stderr:\n{stderr}"
        );
    }

    let bytes = std::fs::metadata(&image)
        .unwrap_or_else(|e| panic!("{scene} ({theme}): no image at {}: {e}", image.display()))
        .len();
    assert!(
        bytes > MIN_IMAGE_BYTES,
        "{scene} ({theme}): the image has only {bytes} bytes; stderr:\n{stderr}"
    );

    let text = std::fs::read_to_string(&tree)
        .unwrap_or_else(|e| panic!("{scene} ({theme}): no tree at {}: {e}", tree.display()));
    let tree: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{scene} ({theme}): the tree is not JSON: {e}"));
    let warnings = tree["warnings"]
        .as_array()
        .unwrap_or_else(|| panic!("{scene} ({theme}): the tree has no warnings list"));
    assert!(
        warnings.is_empty(),
        "{scene} ({theme}): the tree has warnings: {warnings:?}"
    );
    let elements = tree["elements"]
        .as_array()
        .unwrap_or_else(|| panic!("{scene} ({theme}): the tree has no elements list"));
    assert!(
        elements.iter().any(|e| e["key"] == window.root),
        "{scene} ({theme}): no element keyed {}",
        window.root
    );
    if let Some(&(_, part)) = OPEN_PARTS.iter().find(|(name, _)| *name == scene) {
        assert!(
            elements.iter().any(|e| e["key"] == part),
            "{scene} ({theme}): no element keyed {part}: the screen is not open"
        );
    }
    if let Some(part) = arriving {
        let at_rest = elements.iter().any(|e| {
            e["key"]
                .as_str()
                .and_then(|key| key.strip_prefix(part))
                .is_some_and(|n| n.parse::<u64>().is_ok())
                && e["opacity"] == 1.0
                && e.get("moving").is_none_or(|moving| moving != true)
        });
        assert!(
            at_rest,
            "{scene} ({theme}): no element keyed {part}N drawn at rest"
        );
    }
    if let Some(part) = scrolled {
        let numbers = |value: &serde_json::Value| -> Vec<f64> {
            value.as_array().map_or_else(Vec::new, |numbers| {
                numbers
                    .iter()
                    .filter_map(serde_json::Value::as_f64)
                    .collect()
            })
        };
        let [width, height] = numbers(&tree["viewport"])[..] else {
            panic!("{scene} ({theme}): the tree has no viewport");
        };
        let inside = elements.iter().filter(|e| e["key"] == part).any(|e| {
            let [x, y, w, h] = numbers(&e["rect"])[..] else {
                return false;
            };
            x >= 0.0 && y >= 0.0 && x + w <= width && y + h <= height
        });
        assert!(
            inside,
            "{scene} ({theme}): no element keyed {part} inside the window"
        );
    }
}
