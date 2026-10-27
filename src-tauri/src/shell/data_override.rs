//! A data folder chosen from outside, for runs that must not touch a library.
//!
//! Setting `MUSIC_APP_DATA_DIR` makes the app keep its database and covers in
//! that folder instead of the app data directory, in any build. It exists for
//! measurements such as the gpui-ce comparison
//! (`odd/tasks/gpui-ce-prototype.md`), which load a synthetic library and must
//! leave the real one -- and a debug build's `dev\` copy -- alone.
//!
//! Not separated, as with `dev\`: the webview's own presentation settings
//! (`settings.json`) and its browser profile stay in the app data directory.

use std::ffi::OsString;
use std::path::PathBuf;

/// The variable that names the folder.
pub const VAR: &str = "MUSIC_APP_DATA_DIR";

/// The folder named by the variable's value, if it names one.
pub fn from_env(value: Option<OsString>) -> Option<PathBuf> {
    // Empty counts as unset, so `MUSIC_APP_DATA_DIR=` cannot point the app at
    // the current directory by accident.
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_means_no_override() {
        assert_eq!(from_env(None), None);
    }

    #[test]
    fn empty_means_no_override() {
        assert_eq!(from_env(Some(OsString::new())), None);
    }

    #[test]
    fn a_path_is_used_as_given() {
        assert_eq!(
            from_env(Some(OsString::from(r"D:\bench\library"))),
            Some(PathBuf::from(r"D:\bench\library"))
        );
    }
}
