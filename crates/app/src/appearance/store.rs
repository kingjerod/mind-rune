//! The themes folder: `themes` beside the settings file, one theme to a file named
//! `{stem}.json`. Whatever else is in it is left alone.

use std::ffi::OsString;
use std::fmt;
use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use mr_core::theme::{MAX_FILE_BYTES, Theme, is_file_stem};
use rune::prefs::Prefs;

use super::{MAX_THEMES, Stored};

/// Tells apart the temporary files of one run.
static NEXT_TMP: AtomicU64 = AtomicU64::new(0);

/// The themes folder: `themes` beside the settings file. None when the settings are kept in
/// memory.
pub fn folder(prefs: &Prefs) -> Option<PathBuf> {
    Some(prefs.path()?.parent()?.join("themes"))
}

/// The themes of the folder at `dir` that read, and how many files were left out beyond the
/// first [`MAX_THEMES`]. A file is one only when it is a regular file, a link to one being
/// followed, of at most [`MAX_FILE_BYTES`], named `{stem}.json` with a stem the app could have
/// made. They are taken in the order of their names; one that cannot be read, or is not a
/// theme, is skipped. A folder that is not there gives nothing, and is not made.
pub fn read_folder(dir: &Path) -> (Vec<Stored>, usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return (Vec::new(), 0);
    };
    let mut files: Vec<(String, PathBuf)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let stem = name.strip_suffix(".json")?;
            if !is_file_stem(stem) {
                return None;
            }
            // Through a link to what it names: a link to a folder is no file.
            let meta = std::fs::metadata(entry.path()).ok()?;
            let small = meta.len() <= MAX_FILE_BYTES as u64;
            (meta.is_file() && small).then(|| (stem.to_owned(), entry.path()))
        })
        .collect();
    files.sort_by(|(_, a), (_, b)| a.file_name().cmp(&b.file_name()));
    let left_out = files.len().saturating_sub(MAX_THEMES);
    let themes = files
        .into_iter()
        .take(MAX_THEMES)
        .filter_map(|(stem, path)| {
            let theme = Theme::parse(&read_at_most(&path).ok()??, &stem).ok()?;
            Some(Stored { stem, theme })
        })
        .collect();
    (themes, left_out)
}

/// The bytes of the file at `path`, a link being followed; none when it is larger than
/// [`MAX_FILE_BYTES`]. Its size is looked at before it is opened, so a large file is never read,
/// nor anything that is not a regular file (a folder, a pipe). It is read no further than one
/// byte past the limit, so a file that grew since is still refused, unread, and what was opened
/// is looked at again, so a name that now stands for something else than a file is refused.
pub fn read_at_most(path: &Path) -> io::Result<Option<Vec<u8>>> {
    let not_a_file = || io::Error::new(io::ErrorKind::InvalidInput, "it is not a file");
    let meta = std::fs::metadata(path)?;
    if !meta.is_file() {
        return Err(not_a_file());
    }
    if meta.len() > MAX_FILE_BYTES as u64 {
        return Ok(None);
    }
    let file = std::fs::File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(not_a_file());
    }
    let mut bytes = Vec::new();
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok((bytes.len() <= MAX_FILE_BYTES).then_some(bytes))
}

/// Whether the folder at `dir` holds `{stem}.json` in any form: a file, a folder, a link, also
/// one to nothing. A name it holds is never written over.
pub fn holds(dir: &Path, stem: &str) -> bool {
    file_of(dir, stem).is_ok_and(|path| path.symlink_metadata().is_ok())
}

/// Writes `json` as the file of the theme `stem` in the folder at `dir`, making the folder: a
/// temporary file, then a rename, so the file is whole, new or as it was.
pub fn write(dir: &Path, stem: &str, json: &str) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    write_whole(&file_of(dir, stem)?, json)
}

/// Why the file of a new theme was not made.
#[derive(Debug)]
pub enum Unwritten {
    /// Something is there under its name already, in some form, and is left as it is.
    Taken(io::Error),
    /// The folder or the file could not be made or written.
    Failed(io::Error),
}

impl fmt::Display for Unwritten {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Unwritten::Taken(error) | Unwritten::Failed(error) => error.fmt(f),
        }
    }
}

/// Writes `json` as the file of a new theme `stem` in the folder at `dir`, making the folder.
/// What is there already under that name, in any form, is left as it is.
pub fn write_new(dir: &Path, stem: &str, json: &str) -> Result<(), Unwritten> {
    std::fs::create_dir_all(dir).map_err(Unwritten::Failed)?;
    let path = file_of(dir, stem).map_err(Unwritten::Failed)?;
    // The name is taken first, by an empty file, so nothing that comes there meanwhile is
    // written over. That file is the app's own, so it goes again when the write fails.
    let claimed = OpenOptions::new().write(true).create_new(true).open(&path);
    match claimed {
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            return Err(Unwritten::Taken(error));
        }
        Err(error) => return Err(Unwritten::Failed(error)),
        Ok(_) => {}
    }
    write_whole(&path, json).map_err(|error| {
        let _ = std::fs::remove_file(&path);
        Unwritten::Failed(error)
    })
}

/// Removes the file of the theme `stem` from the folder at `dir`, and nothing else.
pub fn remove(dir: &Path, stem: &str) -> io::Result<()> {
    std::fs::remove_file(file_of(dir, stem)?)
}

/// The file of the theme `stem` in the folder at `dir`. A stem the app could not have made is
/// an error, so no other file is ever written or removed.
fn file_of(dir: &Path, stem: &str) -> io::Result<PathBuf> {
    if !is_file_stem(stem) {
        let error = "that is not the name of a theme's file";
        return Err(io::Error::new(io::ErrorKind::InvalidInput, error));
    }
    Ok(dir.join(format!("{stem}.json")))
}

/// Writes `text` to the file at `path` whole, as Rune writes the settings file: into a new
/// temporary file beside it, which is synced and then renamed over it. The temporary file goes
/// again when that fails. Its name starts with a dot and ends in `.tmp`, so it is never read as
/// a theme. The folder is not made.
pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    let Some(name) = path.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "no file is named",
        ));
    };
    let dir = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = OsString::from(".");
    tmp.push(name);
    let seq = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
    tmp.push(format!(".{}.{seq}.tmp", std::process::id()));
    let tmp = dir.join(tmp);
    // A new file only: never one that is there, nor through a link.
    let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let result = (|| {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}
