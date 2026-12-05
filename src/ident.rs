use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::Hasher;
#[cfg(unix)]
use std::io::Read;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[cfg(unix)]
fn urandom(buf: &mut [u8]) -> Result<(), String> {
    let mut f = fs::File::open("/dev/urandom").map_err(|e| e.to_string())?;
    f.read_exact(buf).map_err(|e| e.to_string())
}

#[cfg(windows)]
fn urandom(buf: &mut [u8]) -> Result<(), String> {
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            algorithm: *mut std::ffi::c_void,
            buffer: *mut u8,
            length: u32,
            flags: u32,
        ) -> i32;
    }
    const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x0000_0002;
    if buf.len() > u32::MAX as usize {
        return Err("random buffer is too large".to_string());
    }
    let status = unsafe {
        BCryptGenRandom(
            std::ptr::null_mut(),
            buf.as_mut_ptr(),
            buf.len() as u32,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status == 0 {
        Ok(())
    } else {
        Err(format!("BCryptGenRandom failed: 0x{status:08x}"))
    }
}

fn hex(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for &c in b {
        s.push_str(&format!("{c:02x}"));
    }
    s
}

fn salt_path(state: &Path) -> PathBuf {
    state.join("blt").join("install-id")
}

fn parse_salt(text: &str) -> Result<[u8; 16], String> {
    let t = text.trim();
    if t.len() != 32 || !t.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("invalid install-id contents".to_string());
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&t[i * 2..i * 2 + 2], 16).map_err(|e| e.to_string())?;
    }
    Ok(out)
}

pub fn install_salt(state: &Path) -> Result<[u8; 16], String> {
    let path = salt_path(state);
    if let Ok(text) = fs::read_to_string(&path) {
        return parse_salt(&text);
    }
    let dir = path.parent().unwrap();
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut fresh = [0u8; 16];
    urandom(&mut fresh)?;
    let tmp = dir.join(format!(".install-id.tmp-{}", std::process::id()));
    {
        let mut opts = fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp).map_err(|e| e.to_string())?;
        f.write_all(hex(&fresh).as_bytes())
            .and_then(|()| f.sync_all())
            .map_err(|e| e.to_string())?;
    }
    match fs::hard_link(&tmp, &path) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => {
            let _ = fs::remove_file(&tmp);
            return Err(e.to_string());
        }
    }
    let _ = fs::remove_file(&tmp);
    if let Ok(d) = fs::File::open(dir) {
        let _ = d.sync_all();
    }
    match fs::read_to_string(&path) {
        Ok(text) => parse_salt(&text),
        Err(e) => Err(e.to_string()),
    }
}

pub fn new_claim_id() -> Result<String, String> {
    let mut b = [0u8; 16];
    urandom(&mut b)?;
    Ok(hex(&b))
}

pub fn new_issue_id(salt: &[u8; 16], taken: impl Fn(&str) -> bool) -> Result<String, String> {
    for _ in 0..256 {
        let mut rand = [0u8; 16];
        urandom(&mut rand)?;
        let mut h = DefaultHasher::new();
        h.write(salt);
        h.write(&rand);
        let key = format!("{:010x}", h.finish() & 0xff_ffff_ffff);
        if crate::issue::valid_key(&key) && !taken(&key) {
            return Ok(key);
        }
    }
    Err("could not allocate a fresh issue key".to_string())
}

#[cfg(test)]
mod tests {
    use super::new_issue_id;

    #[test]
    fn new_keys_have_ten_characters_and_skip_taken_ones() {
        let salt = [7u8; 16];
        for _ in 0..200 {
            let key = new_issue_id(&salt, |_| false).unwrap();
            assert_eq!(key.len(), 10, "{key}");
            assert!(crate::issue::valid_key(&key), "{key}");
        }
        let calls = std::cell::Cell::new(0);
        let key = new_issue_id(&salt, |_| {
            calls.set(calls.get() + 1);
            calls.get() < 3
        })
        .unwrap();
        assert_eq!(calls.get(), 3);
        assert_eq!(key.len(), 10);
        assert!(new_issue_id(&salt, |_| true).is_err());
    }

    #[test]
    fn new_keys_use_all_forty_bits() {
        let salt = [7u8; 16];
        let mut seen = [false; 10];
        for _ in 0..200 {
            let key = new_issue_id(&salt, |_| false).unwrap();
            for (flag, c) in seen.iter_mut().zip(key.chars()) {
                if c != '0' {
                    *flag = true;
                }
            }
        }
        assert_eq!(seen, [true; 10]);
    }
}
