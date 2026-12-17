//! Game-derived data stays out of source directories.
//!
//! Everything larp produces from the user's files (converted assets,
//! prepared images, shader caches, crash dumps) is as much "from the game"
//! as the files themselves. Every tool that writes such output must call
//! [`ensure_outside_repo`] on the destination first.
//! By default the entire repository is refused. An explicit workspace-local
//! run (`LARP_WORKSPACE_DATA=1`) may use only the compiled checkout's ignored
//! `.cache`, `cache`, `data` and `logs` directories.

use std::path::{Component, Path, PathBuf};

/// Marker file at the root of the source tree.
pub const ROOT_MARKER: &str = ".larp-root";

/// The source tree this binary was compiled from.
fn compiled_workspace_root() -> PathBuf {
    // crates/larp-core -> workspace root
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

#[derive(Debug, thiserror::Error)]
pub enum PolicyError {
    #[error(
        "refusing to use {path} for game-derived data: it is inside the larp source tree \
         ({root}). Keep game files, caches and outputs outside the repository"
    )]
    InsideRepo { path: PathBuf, root: PathBuf },
    #[error("cannot resolve {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

/// Refuses source-tree outputs, except explicitly enabled workspace data roots.
///
/// `path` does not have to exist yet. Two checks are made:
/// 1. it is not below the source tree this binary was built from;
/// 2. none of its ancestors contains the [`ROOT_MARKER`] file (catches
///    other clones/copies of the repository).
pub fn ensure_outside_repo(path: &Path) -> Result<(), PolicyError> {
    check_destination(path, std::env::var_os("LARP_WORKSPACE_DATA").is_some_and(|v| v == "1"))
}

fn check_destination(path: &Path, allow_workspace_data: bool) -> Result<(), PolicyError> {
    let resolved = resolve(path)?;
    let compiled_root = std::fs::canonicalize(compiled_workspace_root()).ok();
    let allowed_root = compiled_root.as_deref().filter(|root| {
        allow_workspace_data && resolved.strip_prefix(root).is_ok_and(|relative| {
            matches!(relative.components().next(), Some(Component::Normal(name))
                if [".cache", "cache", "data", "logs"].iter().any(|allowed| name == *allowed))
        })
    });
    if let Some(root) = &compiled_root
        && root.join(ROOT_MARKER).is_file()
        && resolved.starts_with(root)
        && allowed_root.is_none()
    {
        return Err(PolicyError::InsideRepo {
            path: path.to_path_buf(),
            root: root.clone(),
        });
    }

    for ancestor in resolved.ancestors() {
        if ancestor.join(ROOT_MARKER).is_file() && Some(ancestor) != allowed_root {
            return Err(PolicyError::InsideRepo {
                path: path.to_path_buf(),
                root: ancestor.to_path_buf(),
            });
        }
    }
    Ok(())
}

/// Canonicalizes the longest existing prefix of `path` and re-appends the
/// rest, so that paths which do not exist yet can still be compared.
fn resolve(path: &Path) -> Result<PathBuf, PolicyError> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|source| PolicyError::Io {
                path: path.to_path_buf(),
                source,
            })?
            .join(path)
    };

    let mut existing = absolute.as_path();
    let mut rest = Vec::new();
    loop {
        match std::fs::canonicalize(existing) {
            Ok(mut out) => {
                // A parent step can bring us back to an existing directory.
                // Follow links there before checking the resulting ancestors.
                let mut recheck = false;
                for component in rest.into_iter().rev() {
                    if component == Component::ParentDir {
                        out.pop();
                        recheck = true;
                    } else {
                        out.push(component);
                        if recheck {
                            match out.canonicalize() {
                                Ok(canon) => out = canon,
                                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                                    recheck = false
                                }
                                Err(source) => return Err(PolicyError::Io { path: out, source }),
                            }
                        }
                    }
                }
                return Ok(out);
            }
            // The last component may be `..` (after a directory that does
            // not exist), which `file_name` does not return.
            Err(source) => match (existing.parent(), existing.components().next_back()) {
                (Some(parent), Some(last)) => {
                    rest.push(last);
                    existing = parent;
                }
                _ => {
                    return Err(PolicyError::Io {
                        path: path.to_path_buf(),
                        source,
                    });
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PolicyError, ROOT_MARKER, check_destination, compiled_workspace_root, ensure_outside_repo};
    use crate::Scratch;
    use std::path::Path;

    fn inside(path: &Path) -> bool {
        matches!(
            ensure_outside_repo(path),
            Err(PolicyError::InsideRepo { .. })
        )
    }

    #[test]
    fn workspace_data_requires_opt_in_and_only_allows_generated_roots() {
        let root = compiled_workspace_root();
        for generated in [".cache", "cache", "data", "logs"] {
            let path = root.join(generated).join("policy-fixture/not-created");
            assert!(matches!(check_destination(&path, false), Err(PolicyError::InsideRepo { .. })));
            check_destination(&path, true).unwrap();
        }
        for source in ["", "crates", "shaders", "target", "cache-other", "data.rs", "cache/../crates"] {
            assert!(matches!(check_destination(&root.join(source), true), Err(PolicyError::InsideRepo { .. })), "{source}");
        }
    }

    #[test]
    fn workspace_opt_in_does_not_allow_a_nested_source_tree() {
        let scratch = Scratch::new("nested-data-policy");
        let copy = scratch.0.join("copy");
        std::fs::create_dir(&copy).unwrap();
        std::fs::write(copy.join(ROOT_MARKER), b"").unwrap();
        assert!(matches!(check_destination(&copy.join("cache"), true), Err(PolicyError::InsideRepo { .. })));
    }

    #[test]
    fn the_tree_this_was_built_from_is_refused() {
        let here = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(inside(here));
        assert!(inside(&here.join("src").join("policy.rs")));
        assert!(inside(&here.join("not").join("there").join("yet")));
        assert!(inside(
            &here.join("..").join("..").join("target").join("cache")
        ));
    }

    #[test]
    fn a_path_outside_any_tree_is_allowed_whether_or_not_it_exists() {
        let scratch = Scratch::new("outside");
        ensure_outside_repo(&scratch.0).unwrap();
        ensure_outside_repo(&scratch.0.join("not").join("there").join("yet")).unwrap();
    }

    #[test]
    fn another_copy_of_the_tree_is_refused_by_its_marker() {
        let scratch = Scratch::new("copy");
        let copy = scratch.0.join("copy");
        std::fs::create_dir_all(copy.join("crates")).unwrap();
        std::fs::write(copy.join(ROOT_MARKER), b"").unwrap();
        assert!(inside(&copy));
        assert!(inside(&copy.join("crates")));
        assert!(inside(&copy.join("target").join("cache").join("ab")));
        ensure_outside_repo(&scratch.0.join("beside")).unwrap();
        // A directory named like the marker is not the marker.
        let other = scratch.0.join("other");
        std::fs::create_dir_all(other.join(ROOT_MARKER)).unwrap();
        ensure_outside_repo(&other.join("cache")).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn links_after_a_missing_directory_still_resolve_to_the_marked_tree() {
        let scratch = Scratch::new("alias");
        let copy = scratch.0.join("copy");
        std::fs::create_dir_all(copy.join("child")).unwrap();
        std::fs::write(copy.join(ROOT_MARKER), b"").unwrap();
        std::os::unix::fs::symlink(copy.join("child"), scratch.0.join("alias")).unwrap();
        assert!(inside(&scratch.0.join("missing/../alias/cache")));
        assert!(inside(&scratch.0.join("missing/../alias/../cache")));
    }

    #[test]
    fn parent_steps_after_a_missing_directory_are_followed() {
        let scratch = Scratch::new("dots");
        let copy = scratch.0.join("copy");
        std::fs::create_dir_all(&copy).unwrap();
        std::fs::write(copy.join(ROOT_MARKER), b"").unwrap();

        // Out of the copy and back to the scratch directory.
        ensure_outside_repo(&scratch.0.join("missing").join("..").join("cache")).unwrap();
        ensure_outside_repo(&copy.join("missing").join("..").join("..").join("cache")).unwrap();
        // From outside into the copy.
        let into = scratch
            .0
            .join("missing")
            .join("..")
            .join("copy")
            .join("cache");
        assert!(inside(&into));
        assert!(inside(
            &copy.join("missing").join("deeper").join("..").join("..")
        ));
        assert!(inside(&copy.join("missing").join(".").join("cache")));
    }
}
