//! One-time adoption of a profile folder named after the old application id.
//!
//! Flatpak names an app's data folder after its id, so moving the id from
//! `ai.storyteller.kasheeda` to `io.github.orabiart.kasheeda` would leave the previous profile
//! behind and start the new id with an empty one. When the old folder is visible, it is copied to
//! the new name once and a `.migrated` marker is written inside it; the old folder itself stays,
//! so a user who goes back to an older build still has their settings. A failure is logged and the
//! launch goes on, so a profile that cannot be copied never stops the app from starting.

use std::path::{Path, PathBuf};

/// The old and new folder names under `~/.var/app`: stable, then nightly.
const ROOTS: [(&str, &str); 2] = [
    ("ai.storyteller.kasheeda", "io.github.orabiart.kasheeda"),
    ("ai.storyteller.kasheeda.nightly-v1", "io.github.orabiart.kasheeda.nightly-v1"),
];

/// The file written inside an old folder once it has been adopted, so it is not copied again.
const MARKER: &str = ".migrated";

/// Adopt the profile the old application id left behind, if it is there. Best effort: every
/// failure is logged and none of them stops the launch.
pub fn adopt_legacy_roots() {
    let Some(base) = app_data_base() else { return };
    adopt_in(&base, &today());
}

/// `~/.var/app`, where Flatpak keeps an app's data folder, when it exists.
fn app_data_base() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").filter(|h| !h.is_empty())?;
    let base = PathBuf::from(home).join(".var").join("app");
    base.is_dir().then_some(base)
}

/// `YYYY-MM-DD`, for the name of a folder kept aside.
fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

/// Copy each old folder that has not been adopted yet. When the new folder is already there, the
/// new one wins and the old one is kept aside as `<old>.bak-<date>` instead of being lost.
fn adopt_in(base: &Path, date: &str) {
    for (old, new) in ROOTS {
        let from = base.join(old);
        if !from.is_dir() || from.join(MARKER).is_file() {
            continue;
        }
        let to = base.join(new);
        if to.exists() {
            let aside = base.join(format!("{old}.bak-{date}"));
            if aside.exists() {
                continue;
            }
            match copy_dir(&from, &aside) {
                Ok(()) => {
                    mark(&from);
                    log::info!("the new profile is in use; the old one was kept at {}", aside.display());
                }
                Err(e) => log::warn!("could not keep the old profile at {}: {e}", aside.display()),
            }
            continue;
        }
        match copy_dir(&from, &to) {
            Ok(()) => {
                mark(&from);
                log::info!("profile adopted from the old application id: {old}");
            }
            Err(e) => log::warn!("could not adopt the profile at {}: {e}", from.display()),
        }
    }
}

/// Records that `dir` has been adopted.
fn mark(dir: &Path) {
    if let Err(e) = std::fs::write(dir.join(MARKER), b"copied to the new application id\n") {
        log::warn!("the profile was copied, but its marker could not be written: {e}");
    }
}

/// Copies `from` into `to`, folders included. A file that cannot be read stops the copy, and the
/// caller leaves the marker off so the next launch tries again.
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else if source.is_file() {
            std::fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder of this test's own, removed when the test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("kasheeda-adopt-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The old profile's settings arrive in the new folder, and the old folder keeps its own.
    #[test]
    fn the_old_profile_is_copied_and_stays_where_it_is() {
        let temp = TempDir::new("copies");
        let base = temp.path();
        let old = base.join(ROOTS[0].0);
        std::fs::create_dir_all(old.join("Fonts")).unwrap();
        std::fs::write(old.join("config.toml"), b"language = \"ar\"\n").unwrap();
        std::fs::write(old.join("Fonts").join("Amiri.ttf"), b"font").unwrap();

        adopt_in(base, "2026-12-26");

        let new = base.join(ROOTS[0].1);
        assert_eq!(std::fs::read(new.join("config.toml")).unwrap(), b"language = \"ar\"\n");
        assert_eq!(std::fs::read(new.join("Fonts").join("Amiri.ttf")).unwrap(), b"font");
        assert_eq!(std::fs::read(old.join("config.toml")).unwrap(), b"language = \"ar\"\n", "the old folder stays");
        assert!(old.join(MARKER).is_file(), "the old folder is marked");

        // A second launch copies nothing again.
        std::fs::write(new.join("config.toml"), b"language = \"en\"\n").unwrap();
        adopt_in(base, "2026-12-27");
        assert_eq!(std::fs::read(new.join("config.toml")).unwrap(), b"language = \"en\"\n");
        assert!(!base.join(format!("{}.bak-2026-12-27", ROOTS[0].0)).exists(), "no second copy");
    }

    /// With both folders there, the new profile wins and the old one is kept aside.
    #[test]
    fn a_new_profile_wins_and_the_old_one_is_kept_aside() {
        let temp = TempDir::new("keeps");
        let base = temp.path();
        std::fs::create_dir_all(base.join(ROOTS[0].0)).unwrap();
        std::fs::write(base.join(ROOTS[0].0).join("config.toml"), b"old").unwrap();
        std::fs::create_dir_all(base.join(ROOTS[0].1)).unwrap();
        std::fs::write(base.join(ROOTS[0].1).join("config.toml"), b"new").unwrap();

        adopt_in(base, "2026-12-26");

        assert_eq!(std::fs::read(base.join(ROOTS[0].1).join("config.toml")).unwrap(), b"new");
        let aside = base.join(format!("{}.bak-2026-12-26", ROOTS[0].0));
        assert_eq!(std::fs::read(aside.join("config.toml")).unwrap(), b"old", "the old settings are kept");
        assert!(base.join(ROOTS[0].0).join(MARKER).is_file());
    }

    /// Nothing to adopt is not an error.
    #[test]
    fn a_missing_old_profile_is_fine() {
        let temp = TempDir::new("missing");
        adopt_in(temp.path(), "2026-12-26");
        assert!(std::fs::read_dir(temp.path()).unwrap().next().is_none(), "nothing was written");
    }
}
