use std::borrow::Cow;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) fn canonical(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    let path = fs::canonicalize(path)?;
    #[cfg(windows)]
    let path = windows::long(&path).unwrap_or(path);
    Ok(plain(&path).into_owned())
}

pub(crate) fn plain(path: &Path) -> Cow<'_, Path> {
    #[cfg(windows)]
    if let Some(path) = windows::without_verbatim(path) {
        return Cow::Owned(path);
    }
    Cow::Borrowed(path)
}

#[cfg(windows)]
mod windows {
    use std::ffi::OsString;
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    use std::path::{Component, Path, PathBuf, Prefix};
    use std::ptr;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetLongPathNameW(short: *const u16, long: *mut u16, size: u32) -> u32;
        #[cfg(test)]
        fn GetShortPathNameW(long: *const u16, short: *mut u16, size: u32) -> u32;
    }

    fn name(
        path: &Path,
        api: unsafe extern "system" fn(*const u16, *mut u16, u32) -> u32,
    ) -> Option<PathBuf> {
        let input: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let capacity = unsafe { api(input.as_ptr(), ptr::null_mut(), 0) };
        if capacity == 0 {
            return None;
        }
        let mut buffer = vec![0; capacity as usize];
        let n = unsafe { api(input.as_ptr(), buffer.as_mut_ptr(), capacity) };
        if n == 0 || n >= capacity {
            return None;
        }
        Some(PathBuf::from(OsString::from_wide(&buffer[..n as usize])))
    }

    pub(super) fn long(path: &Path) -> Option<PathBuf> {
        name(path, GetLongPathNameW)
    }

    pub(super) fn without_verbatim(path: &Path) -> Option<PathBuf> {
        let Some(Component::Prefix(prefix)) = path.components().next() else {
            return None;
        };
        let (skip, start): (usize, &[u16]) = match prefix.kind() {
            Prefix::VerbatimDisk(_) => (4, &[]),
            Prefix::VerbatimUNC(..) => (8, &[92, 92]),
            _ => return None,
        };
        let wide: Vec<_> = start
            .iter()
            .copied()
            .chain(path.as_os_str().encode_wide().skip(skip))
            .collect();
        Some(PathBuf::from(OsString::from_wide(&wide)))
    }

    #[cfg(test)]
    mod tests {
        use super::{GetShortPathNameW, name, without_verbatim};
        use crate::paths::canonical;
        use std::path::{Component, Path, PathBuf, Prefix};

        fn has_verbatim(path: &Path) -> bool {
            matches!(
                path.components().next(),
                Some(Component::Prefix(prefix))
                    if matches!(
                        prefix.kind(),
                        Prefix::VerbatimDisk(_) | Prefix::VerbatimUNC(..)
                    )
            )
        }

        fn short_alias(long: &Path) -> Option<PathBuf> {
            let mut suffix = PathBuf::new();
            for ancestor in long.ancestors() {
                if let Some(alias) = name(ancestor, GetShortPathNameW)
                    && !alias.as_os_str().eq_ignore_ascii_case(ancestor.as_os_str())
                {
                    return Some(alias.join(&suffix));
                }
                let name = ancestor.file_name()?;
                suffix = Path::new(name).join(&suffix);
            }
            None
        }

        #[test]
        fn without_verbatim_drops_the_drive_prefix() {
            assert_eq!(
                without_verbatim(Path::new(r"\\?\C:\Users\Example")).as_deref(),
                Some(Path::new(r"C:\Users\Example"))
            );
        }

        #[test]
        fn without_verbatim_drops_the_unc_prefix() {
            assert_eq!(
                without_verbatim(Path::new(r"\\?\UNC\server\share\dir")).as_deref(),
                Some(Path::new(r"\\server\share\dir"))
            );
        }

        #[test]
        fn canonical_gives_one_name_for_the_short_and_long_forms() {
            let dir = crate::issue::TestDir::new("windows-long-path");
            let long_dir = dir.0.join("A directory with a long name");
            std::fs::create_dir(&long_dir).unwrap();
            let long = canonical(&long_dir).unwrap();
            assert!(!has_verbatim(&long), "{}", long.display());
            let pair = short_alias(&long).map(|short| (short, long)).or_else(|| {
                let long = canonical(std::env::temp_dir()).ok()?;
                Some((short_alias(&long)?, long))
            });
            let Some((short, long)) = pair else {
                eprintln!("no 8.3 alias found: alias check skipped");
                return;
            };
            let short = canonical(&short).unwrap();
            assert!(!has_verbatim(&short), "{}", short.display());
            assert_eq!(short, long);
        }
    }
}
