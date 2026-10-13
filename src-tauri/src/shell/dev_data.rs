//! A data folder of its own for development builds.
//!
//! Dev and the installed app share an identifier, so they used to share one
//! `library.db`. That broke the installed app outright: a dev run applies
//! migrations the installed build has never heard of, and sqlx refuses to
//! open a database with an applied migration it does not know -- the app
//! exited before its window appeared.
//!
//! So a debug build keeps everything under `dev\` inside the app's data
//! folder, and fills it once from the real one: a consistent snapshot of the
//! library and a copy of the cover art. The copy only ever goes one way.
//! Whatever dev does to its database afterwards stays in `dev\`.
//!
//! Not separated: files the library merely points at -- your music folders
//! and tracks already downloaded -- are the same files in both, and the
//! webview's own presentation settings (`settings.json`) are shared.

use std::path::{Path, PathBuf};

/// Where a development build keeps its data, given where the app keeps its.
pub fn dev_dir(production: &Path) -> PathBuf {
    production.join("dev")
}

/// What [`seed`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Seeded {
    /// Dev already has a library of its own; nothing was touched.
    AlreadyThere,
    /// Copied from the real library.
    FromProduction { covers: usize },
    /// There is no real library to copy, so dev starts empty.
    Empty,
}

/// Fills a new dev folder from the real one, once.
///
/// Never writes inside `production` except to create `dev\` itself, and
/// never replaces anything dev already has.
pub async fn seed(production: &Path, dev: &Path) -> Result<Seeded, String> {
    let dev_library = dev.join("library.db");
    if dev_library.exists() {
        return Ok(Seeded::AlreadyThere);
    }
    let library = production.join("library.db");
    if !library.exists() {
        return Ok(Seeded::Empty);
    }

    music_core::db::snapshot_into(&library, &dev_library).await?;
    let covers = copy_new_files(&production.join("covers"), &dev.join("covers"))
        .map_err(|e| format!("the library was copied, but its covers were not: {e}"))?;
    Ok(Seeded::FromProduction { covers })
}

/// Copies every file under `from` that `to` does not already have.
fn copy_new_files(from: &Path, to: &Path) -> std::io::Result<usize> {
    if !from.is_dir() {
        return Ok(0);
    }
    std::fs::create_dir_all(to)?;
    let mut copied = 0;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copied += copy_new_files(&entry.path(), &target)?;
        } else if !target.exists() {
            std::fs::copy(entry.path(), &target)?;
            copied += 1;
        }
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run<F: std::future::Future>(future: F) -> F::Output {
        music_core::runtime::handle().block_on(future)
    }

    fn fresh(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("music-app-dev-data-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Every file under `dir`, with its bytes, to prove nothing changed.
    fn contents(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        for entry in walk(dir) {
            out.push((entry.clone(), std::fs::read(&entry).unwrap()));
        }
        out.sort();
        out
    }

    fn walk(dir: &Path) -> Vec<PathBuf> {
        let mut out = Vec::new();
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            if entry.path().is_dir() {
                out.extend(walk(&entry.path()));
            } else {
                out.push(entry.path());
            }
        }
        out
    }

    /// A real library with one track and some cover art, closed again.
    fn production(name: &str) -> PathBuf {
        let dir = fresh(name);
        run(async {
            let db = music_core::db::init(&dir).await.unwrap();
            save_a_setting(&db).await;
            db.pool.close().await;
        });
        std::fs::create_dir_all(dir.join("covers").join("generated")).unwrap();
        std::fs::write(dir.join("covers").join("abc.jpg"), b"cover").unwrap();
        std::fs::write(dir.join("covers").join("generated").join("p.png"), b"placeholder").unwrap();
        dir
    }

    async fn save_a_setting(db: &music_core::db::Db) {
        music_core::settings::save(&db.pool, music_core::settings::Setting::Volume(0.5))
            .await
            .unwrap();
    }

    #[test]
    fn dev_gets_a_copy_of_the_library_and_its_covers() {
        let prod = production("copy");
        let dev = dev_dir(&prod);

        let seeded = run(seed(&prod, &dev)).unwrap();

        assert_eq!(seeded, Seeded::FromProduction { covers: 2 });
        assert_eq!(std::fs::read(dev.join("covers").join("abc.jpg")).unwrap(), b"cover");
        assert!(dev.join("covers").join("generated").join("p.png").exists());
        let volume = run(async {
            let db = music_core::db::init(&dev).await.unwrap();
            music_core::settings::load(&db.pool).await.volume
        });
        assert_eq!(volume, 0.5, "the copy holds what the real library held");
    }

    /// The whole point: whatever dev does, the real data stays as it was.
    #[test]
    fn nothing_dev_does_reaches_the_real_library() {
        let prod = production("one-way");
        let before: Vec<_> = contents(&prod)
            .into_iter()
            .filter(|(path, _)| !path.starts_with(dev_dir(&prod)))
            .collect();

        let dev = dev_dir(&prod);
        run(seed(&prod, &dev)).unwrap();
        run(async {
            let db = music_core::db::init(&dev).await.unwrap();
            music_core::settings::save(&db.pool, music_core::settings::Setting::Volume(0.1))
                .await
                .unwrap();
            db.pool.close().await;
        });

        let after: Vec<_> = contents(&prod)
            .into_iter()
            .filter(|(path, _)| !path.starts_with(dev_dir(&prod)))
            .collect();
        let changed: Vec<_> = after
            .iter()
            .filter(|file| !before.contains(file))
            .map(|(path, bytes)| (path.file_name().unwrap().to_owned(), bytes.len()))
            .chain(before.iter().filter(|file| !after.contains(file)).map(|(path, _)| (path.file_name().unwrap().to_owned(), usize::MAX)))
            .collect();
        assert!(changed.is_empty(), "real files changed (name, new length; MAX = gone): {changed:?}");
    }

    #[test]
    fn a_dev_library_that_exists_is_never_replaced() {
        let prod = production("kept");
        let dev = dev_dir(&prod);
        std::fs::create_dir_all(&dev).unwrap();
        std::fs::write(dev.join("library.db"), b"dev's own").unwrap();

        assert_eq!(run(seed(&prod, &dev)).unwrap(), Seeded::AlreadyThere);
        assert_eq!(std::fs::read(dev.join("library.db")).unwrap(), b"dev's own");
    }

    #[test]
    fn with_no_real_library_dev_starts_empty() {
        let prod = fresh("nothing");
        let dev = dev_dir(&prod);
        assert_eq!(run(seed(&prod, &dev)).unwrap(), Seeded::Empty);
        assert!(!dev.join("library.db").exists());
    }
}
