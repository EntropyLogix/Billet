use std::ffi::{CString, OsString, c_char, c_int};
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

pub fn can_execute(path: &Path) -> bool {
    const X_OK: c_int = 1;
    let Ok(path) = CString::new(path.as_os_str().as_encoded_bytes()) else {
        return false;
    };
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        unsafe extern "C" {
            fn faccessat(dir: c_int, path: *const c_char, mode: c_int, flags: c_int) -> c_int;
        }
        #[cfg(target_os = "linux")]
        let (dir, flags) = (-100, 0x200);
        #[cfg(target_os = "macos")]
        let (dir, flags) = (-2, 0x10);
        unsafe { faccessat(dir, path.as_ptr(), X_OK, flags) == 0 }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        unsafe extern "C" {
            fn access(path: *const c_char, mode: c_int) -> c_int;
        }
        unsafe { access(path.as_ptr(), X_OK) == 0 }
    }
}

pub fn default_path() -> OsString {
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        unsafe extern "C" {
            fn confstr(name: c_int, buf: *mut c_char, len: usize) -> usize;
        }
        #[cfg(target_os = "linux")]
        let name = 0;
        #[cfg(target_os = "macos")]
        let name = 1;
        let len = unsafe { confstr(name, std::ptr::null_mut(), 0) };
        if len > 1 {
            let mut bytes = vec![0; len];
            let actual = unsafe { confstr(name, bytes.as_mut_ptr().cast(), len) };
            if actual == len && bytes.pop() == Some(0) {
                return OsString::from_vec(bytes);
            }
        }
    }
    OsString::from("/bin:/usr/bin")
}
