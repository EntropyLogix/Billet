use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub const FILE: &str = ".hold.tmp-hold";
pub const OWNER_ENV: &str = "BLT_LOOP_HOLD_PID";

#[cfg(unix)]
pub fn pid_running(pid: &[u8]) -> bool {
    use std::ffi::CString;
    use std::os::raw::c_int;
    unsafe extern "C" {
        fn kill(pid: c_int, sig: c_int) -> c_int;
    }
    let Ok(text) = CString::new(pid) else {
        return false;
    };
    let Ok(text) = text.to_str() else {
        return false;
    };
    let Ok(pid) = text.parse::<c_int>() else {
        return false;
    };
    if pid <= 0 {
        return false;
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    if let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat"))
        && let Some(pos) = stat.rfind(')')
    {
        let state = stat[pos + 1..].trim_start().as_bytes().first().copied();
        if state == Some(b'Z') {
            return false;
        }
    }
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn sysctl(
                name: *const c_int,
                namelen: u32,
                oldp: *mut core::ffi::c_void,
                oldlenp: *mut usize,
                newp: *mut core::ffi::c_void,
                newlen: usize,
            ) -> c_int;
        }
        const CTL_KERN: c_int = 1;
        const KERN_PROC: c_int = 14;
        const KERN_PROC_PID: c_int = 1;
        const SZOMB: u8 = 5;
        let mib = [CTL_KERN, KERN_PROC, KERN_PROC_PID, pid];
        let mut info = [0u8; 648];
        let mut len = info.len();
        let got = unsafe {
            sysctl(
                mib.as_ptr(),
                4,
                info.as_mut_ptr().cast(),
                &mut len,
                std::ptr::null_mut(),
                0,
            )
        };
        if got == 0 && len >= 37 && info[36] == SZOMB {
            return false;
        }
    }
    const EPERM: c_int = 1;
    let result = unsafe { kill(pid, 0) };
    result == 0 || std::io::Error::last_os_error().raw_os_error() == Some(EPERM)
}

#[cfg(windows)]
pub fn pid_running(pid: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(pid) else {
        return false;
    };
    let Ok(pid) = text.parse::<u32>() else {
        return false;
    };
    if pid == 0 {
        return false;
    }
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut core::ffi::c_void;
        fn WaitForSingleObject(handle: *mut core::ffi::c_void, ms: u32) -> u32;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }
    const SYNCHRONIZE: u32 = 0x0010_0000;
    let handle = unsafe { OpenProcess(SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        return false;
    }
    let waited = unsafe { WaitForSingleObject(handle, 0) };
    unsafe { CloseHandle(handle) };
    waited == 0x102
}

#[derive(Clone, Debug)]
pub struct Record {
    pub command: String,
    pub started: String,
    pub pid: String,
}

impl Record {
    pub fn running(&self) -> bool {
        pid_running(self.pid.as_bytes())
    }
}

pub enum State {
    Active(Record),
    LeftBehind(Record),
}

impl State {
    pub fn record(&self) -> &Record {
        match self {
            State::Active(record) | State::LeftBehind(record) => record,
        }
    }

    pub fn active(&self) -> bool {
        matches!(self, State::Active(_))
    }
}

pub fn path(billet: &Path) -> PathBuf {
    billet.join(FILE)
}

pub fn display_path(billet: &Path) -> String {
    crate::store::path_text(crate::store::diagnostic_path(&path(billet)))
}

pub fn read(billet: &Path) -> Result<Option<Record>, String> {
    let path = path(billet);
    if crate::store::metadata_of(&path, false)?.is_none() {
        return Ok(None);
    }
    let bytes = fs::read(&path).map_err(|e| format!("cannot read: {e}"))?;
    let text = String::from_utf8_lossy(&bytes);
    let mut command = None;
    let mut started = None;
    let mut pid = None;
    for line in text.lines() {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(value) = line.strip_prefix("command: ") {
            command = Some(value.to_string());
        } else if let Some(value) = line.strip_prefix("started: ") {
            started = Some(value.to_string());
        } else if let Some(value) = line.strip_prefix("pid: ") {
            pid = Some(value.to_string());
        }
    }
    Ok(Some(Record {
        command: command.unwrap_or_else(|| "unknown".to_string()),
        started: started.unwrap_or_else(|| "unknown".to_string()),
        pid: pid.unwrap_or_default(),
    }))
}

pub fn state(billet: &Path) -> Result<Option<State>, String> {
    let Some(record) = read(billet)? else {
        return Ok(None);
    };
    Ok(Some(if record.running() {
        State::Active(record)
    } else {
        State::LeftBehind(record)
    }))
}

pub struct Guard {
    billet: PathBuf,
    pid: String,
}

impl Guard {
    pub fn path(&self) -> PathBuf {
        path(&self.billet)
    }
}

pub fn acquire(billet: &Path, command: &str) -> Result<Guard, String> {
    let command: String = command
        .chars()
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .collect();
    let started = crate::clock::now_iso();
    let pid = std::process::id().to_string();
    let text = format!("command: {command}\nstarted: {started}\npid: {pid}\n");
    let hold = path(billet);
    let dir = hold.parent().ok_or("no parent directory")?;
    let display = crate::store::path_text(crate::store::diagnostic_path(&hold));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    for attempt in 0..16u32 {
        let tmp = dir.join(format!(
            ".hold.tmp-hold.tmp-{}-{attempt}",
            std::process::id()
        ));
        let mut file = match options.open(&tmp) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("create temp for {display}: {e}")),
        };
        let write_result = file
            .write_all(text.as_bytes())
            .and_then(|()| file.sync_all());
        drop(file);
        if let Err(e) = write_result {
            let _ = fs::remove_file(&tmp);
            return Err(format!("write {display}: {e}"));
        }
        let linked = fs::hard_link(&tmp, &hold);
        let _ = fs::remove_file(&tmp);
        match linked {
            Ok(()) => {
                return Ok(Guard {
                    billet: billet.to_path_buf(),
                    pid,
                });
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
                if let Some(state) = state(billet)? {
                    let record = state.record();
                    return Err(if state.active() {
                        format!(
                            "a number hold is active: {} since {} (process {})",
                            record.command, record.started, record.pid
                        )
                    } else {
                        format!(
                            "a number hold is left behind: {} since {} (process {})",
                            record.command, record.started, record.pid
                        )
                    });
                }
            }
            Err(e) => return Err(format!("link {display}: {e}")),
        }
    }
    Err(format!("could not create temp file for {display}"))
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Ok(Some(record)) = read(&self.billet)
            && record.pid == self.pid
        {
            let _ = fs::remove_file(path(&self.billet));
        }
    }
}
