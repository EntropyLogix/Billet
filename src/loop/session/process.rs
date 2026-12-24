use super::Setting;
use crate::os_from_bytes;
use std::env;
#[cfg(windows)]
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};

#[cfg(unix)]
fn random_bytes(out: &mut [u8]) -> io::Result<()> {
    fs::File::open("/dev/urandom")?.read_exact(out)
}

#[cfg(windows)]
fn random_bytes(out: &mut [u8]) -> io::Result<()> {
    #[link(name = "bcrypt")]
    unsafe extern "system" {
        fn BCryptGenRandom(
            handle: *mut core::ffi::c_void,
            buffer: *mut u8,
            length: u32,
            flags: u32,
        ) -> i32;
    }
    let status =
        unsafe { BCryptGenRandom(std::ptr::null_mut(), out.as_mut_ptr(), out.len() as u32, 2) };
    if status < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub(crate) fn new_uuid() -> io::Result<String> {
    let mut bytes = [0u8; 16];
    random_bytes(&mut bytes)?;
    bytes[6] = (bytes[6] & 15) | 0x40;
    bytes[8] = (bytes[8] & 63) | 0x80;
    Ok(format!(
        "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
        bytes[0],
        bytes[1],
        bytes[2],
        bytes[3],
        bytes[4],
        bytes[5],
        bytes[6],
        bytes[7],
        bytes[8],
        bytes[9],
        bytes[10],
        bytes[11],
        bytes[12],
        bytes[13],
        bytes[14],
        bytes[15]
    ))
}

pub(crate) fn make_tmp() -> io::Result<PathBuf> {
    let base = env::var_os("TMPDIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let base = if base.exists() {
        crate::paths::canonical(&base).unwrap_or(base)
    } else {
        crate::paths::plain(&base).into_owned()
    };
    const ALNUM: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    for _ in 0..128 {
        let mut bytes = [0u8; 10];
        random_bytes(&mut bytes)?;
        let name: String = bytes
            .iter()
            .map(|byte| ALNUM[(byte % 62) as usize] as char)
            .collect();
        let dir = base.join(format!("tmp.{name}"));
        #[cfg(unix)]
        let result = {
            use std::os::unix::fs::DirBuilderExt;
            let mut builder = fs::DirBuilder::new();
            builder.mode(0o700);
            builder.create(&dir)
        };
        #[cfg(not(unix))]
        let result = fs::DirBuilder::new().create(&dir);
        match result {
            Ok(()) => return Ok(dir),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "tmp names exhausted",
    ))
}

pub(crate) fn agent_args(
    setting: &Setting,
    resumed: bool,
    sid: &[u8],
    dirs: &[Vec<u8>],
    system: &[u8],
    prompt: &[u8],
    export: Option<&[u8]>,
) -> Vec<OsString> {
    let agent = setting.agent.as_str();
    let model = setting.model.as_bytes();
    let effort = setting.effort.as_bytes();
    if !matches!(
        agent,
        "claude" | "codex" | "agy" | "opencode" | "devin" | "pi"
    ) {
        return Vec::new();
    }
    let mut args: Vec<OsString> = Vec::new();
    let push = |args: &mut Vec<OsString>, bytes: &[u8]| {
        args.push(os_from_bytes(bytes));
    };
    match agent {
        "claude" => {
            push(&mut args, b"-p");
            if resumed {
                push(&mut args, b"-r");
                push(&mut args, sid);
            } else {
                push(&mut args, b"--session-id");
                push(&mut args, sid);
            }
            if !model.is_empty() {
                push(&mut args, b"--model");
                push(&mut args, model);
            }
            if !effort.is_empty() {
                push(&mut args, b"--effort");
                push(&mut args, effort);
            }
            push(&mut args, b"--permission-mode");
            push(&mut args, b"auto");
            for dir in dirs {
                push(&mut args, b"--add-dir");
                push(&mut args, dir);
            }
            if !system.is_empty() {
                push(&mut args, b"--append-system-prompt");
                push(&mut args, system);
            }
            push(&mut args, b"--");
            push(&mut args, prompt);
        }
        "codex" => {
            push(&mut args, b"exec");
            if resumed {
                push(&mut args, b"resume");
            }
            push(&mut args, b"--json");
            push(&mut args, b"--skip-git-repo-check");
            if !model.is_empty() {
                push(&mut args, b"-m");
                push(&mut args, model);
            }
            if !effort.is_empty() {
                push(&mut args, b"-c");
                let mut option = b"model_reasoning_effort=".to_vec();
                option.extend_from_slice(effort);
                push(&mut args, &option);
            }
            push(&mut args, b"-c");
            push(&mut args, b"model_verbosity=\"low\"");
            push(&mut args, b"-c");
            push(&mut args, b"model_reasoning_summary=\"none\"");
            if resumed {
                let mut roots = b"[".to_vec();
                for (index, dir) in dirs.iter().enumerate() {
                    if index > 0 {
                        roots.push(b',');
                    }
                    roots.extend_from_slice(
                        serde_json::to_string(&String::from_utf8_lossy(dir).into_owned())
                            .unwrap_or_default()
                            .as_bytes(),
                    );
                }
                roots.push(b']');
                for option in [
                    b"sandbox_mode=\"workspace-write\"".as_slice(),
                    b"approval_policy=\"on-request\"".as_slice(),
                    b"approvals_reviewer=\"auto_review\"".as_slice(),
                ] {
                    push(&mut args, b"-c");
                    push(&mut args, option);
                }
                push(&mut args, b"-c");
                let mut option = b"sandbox_workspace_write.writable_roots=".to_vec();
                option.extend_from_slice(&roots);
                push(&mut args, &option);
                push(&mut args, sid);
            } else {
                push(&mut args, b"--approve-for-me");
                for dir in dirs {
                    push(&mut args, b"--add-dir");
                    push(&mut args, dir);
                }
            }
            let mut prompt = prompt.to_vec();
            if !system.is_empty() {
                prompt.extend_from_slice(b"\n\n");
                prompt.extend_from_slice(system);
            }
            push(&mut args, &prompt);
        }
        "opencode" => {
            push(&mut args, b"run");
            push(&mut args, b"--auto");
            push(&mut args, b"--format");
            push(&mut args, b"json");
            if !model.is_empty() {
                let mut option = model.to_vec();
                if !effort.is_empty() {
                    option.push(b'#');
                    option.extend_from_slice(effort);
                }
                push(&mut args, b"--model");
                push(&mut args, &option);
            }
            if resumed {
                push(&mut args, b"--session");
                push(&mut args, sid);
            }
            let mut prompt = prompt.to_vec();
            if !system.is_empty() {
                prompt.extend_from_slice(b"\n\n");
                prompt.extend_from_slice(system);
            }
            push(&mut args, &prompt);
        }
        "pi" => {
            push(&mut args, b"--mode");
            push(&mut args, b"json");
            if resumed {
                push(&mut args, b"--session");
                push(&mut args, sid);
            } else {
                push(&mut args, b"--session-id");
                push(&mut args, sid);
            }
            if !model.is_empty() {
                push(&mut args, b"--model");
                push(&mut args, model);
            }
            if !effort.is_empty() {
                push(&mut args, b"--thinking");
                push(&mut args, effort);
            }
            let mut prompt = prompt.to_vec();
            if !system.is_empty() {
                prompt.extend_from_slice(b"\n\n");
                prompt.extend_from_slice(system);
            }
            push(&mut args, &prompt);
        }
        "devin" => {
            push(&mut args, b"--process-model");
            push(&mut args, b"in-process");
            push(&mut args, b"--permission-mode");
            push(&mut args, b"dangerous");
            push(&mut args, b"--respect-workspace-trust");
            push(&mut args, b"false");
            if !model.is_empty() {
                push(&mut args, b"--model");
                push(&mut args, model);
            }
            if let Some(export) = export {
                push(&mut args, b"--export");
                push(&mut args, export);
            }
            if resumed {
                push(&mut args, b"--resume");
                push(&mut args, sid);
            }
            let mut prompt = prompt.to_vec();
            if !system.is_empty() {
                prompt.extend_from_slice(b"\n\n");
                prompt.extend_from_slice(system);
            }
            push(&mut args, b"-p");
            push(&mut args, &prompt);
        }
        _ => {
            push(&mut args, b"--output-format");
            push(&mut args, b"stream-json");
            push(&mut args, b"--dangerously-skip-permissions");
            if !model.is_empty() {
                push(&mut args, b"--model");
                push(&mut args, model);
            }
            if !effort.is_empty() {
                push(&mut args, b"--effort");
                push(&mut args, effort);
            }
            for dir in dirs {
                push(&mut args, b"--add-dir");
                push(&mut args, dir);
            }
            if resumed {
                push(&mut args, b"--conversation");
                push(&mut args, sid);
            }
            let mut prompt = prompt.to_vec();
            if !system.is_empty() {
                prompt.extend_from_slice(b"\n\n");
                prompt.extend_from_slice(system);
            }
            push(&mut args, b"-p");
            push(&mut args, &prompt);
        }
    }
    let mut full = vec![OsString::from(agent)];
    full.extend(args);
    full
}

fn exit_code(status: &ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        128 + status.signal().unwrap_or_default()
    }
    #[cfg(not(unix))]
    {
        1
    }
}

pub(crate) struct AgentRun {
    pub code: i32,
    pub output: Vec<u8>,
}

fn spawn_agent(
    args: &[OsString],
    cwd: &Path,
    tmp: &Path,
    stdout: Stdio,
    stderr: Stdio,
    supervised: bool,
) -> io::Result<Option<Child>> {
    let agent = args.first().map(OsString::as_os_str).unwrap_or_default();
    let Some(name) = agent.to_str() else {
        return Ok(None);
    };
    let Some(exe) = crate::on_path(name, Some(cwd)) else {
        return Ok(None);
    };
    let mut command = Command::new(exe);
    command
        .args(&args[1..])
        .current_dir(crate::paths::plain(cwd).as_ref())
        .env("TMPDIR", tmp)
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr);
    if supervised {
        command.env("BLT_LOOP_SUPERVISED", "1");
    }
    let child = command.spawn()?;
    Ok(Some(child))
}

pub(crate) fn launch_logged(
    args: &[OsString],
    cwd: &Path,
    tmp: &Path,
    log: &fs::File,
) -> io::Result<i32> {
    if args.is_empty() {
        return Ok(0);
    }
    let stdout = Stdio::from(log.try_clone()?);
    let stderr = Stdio::from(log.try_clone()?);
    let Some(mut child) = spawn_agent(args, cwd, tmp, stdout, stderr, true)? else {
        return Ok(127);
    };
    match child.wait() {
        Ok(status) => Ok(exit_code(&status)),
        Err(_) => Ok(126),
    }
}

pub(crate) fn launch_captured(args: &[OsString], cwd: &Path, tmp: &Path) -> io::Result<AgentRun> {
    if args.is_empty() {
        return Ok(AgentRun {
            code: 0,
            output: Vec::new(),
        });
    }
    let (mut reader, writer) = io::pipe()?;
    let Some(mut child) = spawn_agent(
        args,
        cwd,
        tmp,
        Stdio::from(writer.try_clone()?),
        Stdio::from(writer.try_clone()?),
        false,
    )?
    else {
        return Ok(AgentRun {
            code: 127,
            output: Vec::new(),
        });
    };
    drop(writer);
    let mut output = Vec::new();
    let _ = reader.read_to_end(&mut output);
    match child.wait() {
        Ok(status) => Ok(AgentRun {
            code: exit_code(&status),
            output,
        }),
        Err(_) => Ok(AgentRun { code: 126, output }),
    }
}

pub(crate) fn run_captured(
    program: &Path,
    args: &[OsString],
    cwd: &Path,
    extra_env: &[(&str, OsString)],
) -> io::Result<(i32, Vec<u8>)> {
    let (mut reader, writer) = io::pipe()?;
    let mut cmd = Command::new(program);
    cmd.args(args)
        .current_dir(crate::paths::plain(cwd).as_ref())
        .stdin(Stdio::null())
        .stdout(Stdio::from(writer.try_clone()?))
        .stderr(Stdio::from(writer.try_clone()?));
    for (key, value) in extra_env {
        cmd.env(key, value);
    }
    drop(writer);
    let mut child = cmd.spawn()?;
    drop(cmd);
    let mut output = Vec::new();
    let _ = reader.read_to_end(&mut output);
    let code = match child.wait() {
        Ok(status) => exit_code(&status),
        Err(_) => 126,
    };
    Ok((code, output))
}

fn read_pid(pid_file: &Path) -> Option<u32> {
    fs::read(pid_file)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|text| text.trim_end_matches('\n').parse::<u32>().ok())
}

fn wait_ready(mut child: Child, pid_file: &Path) -> io::Result<u32> {
    let pid = child.id();
    for _ in 0..200 {
        if read_pid(pid_file) == Some(pid) {
            drop(child);
            return Ok(pid);
        }
        match child.try_wait() {
            Ok(Some(_)) => {
                if read_pid(pid_file) == Some(pid) {
                    drop(child);
                    return Ok(pid);
                }
                return Err(io::Error::other("session process did not start"));
            }
            Ok(None) => std::thread::sleep(std::time::Duration::from_millis(25)),
            Err(error) => return Err(error),
        }
    }
    if read_pid(pid_file) == Some(pid) {
        drop(child);
        return Ok(pid);
    }
    let _ = child.kill();
    let _ = child.wait();
    Err(io::Error::other("session process did not start"))
}

pub(crate) fn check_program(path: &Path) -> Result<(), String> {
    let shown = String::from_utf8_lossy(&crate::path_bytes(path)).into_owned();
    let output = match Command::new(path)
        .arg("--version")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        Ok(output) => output,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(format!("blt-loop at {shown} is missing."));
        }
        Err(_) => return Ok(()),
    };
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let Some(found) = text
        .lines()
        .find_map(|line| line.strip_prefix("blt-loop "))
        .map(str::trim)
        .filter(|version| !version.is_empty())
    else {
        return Err(format!("blt-loop at {shown} gives no version."));
    };
    let own = env!("CARGO_PKG_VERSION");
    if found == own {
        return Ok(());
    }
    Err(format!(
        "blt-loop at {shown} is version {found}; this engine is version {own}. Start the run again to use version {found}."
    ))
}

pub(crate) fn detach(
    args: &[OsString],
    cwd: &Path,
    pid_file: &Path,
    blt_dir: Option<&[u8]>,
) -> io::Result<u32> {
    let mut cmd = Command::new(crate::start_path()?);
    cmd.args(args)
        .current_dir(crate::paths::plain(cwd).as_ref())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        cmd.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0000_0008 | 0x0000_0200);
        cmd.env("BLT_LOOP_WORKER_JOB", "1");
    }
    if let Some(dir) = blt_dir {
        cmd.env("BLT_DIR", os_from_bytes(dir));
    }
    let child = cmd.spawn()?;
    wait_ready(child, pid_file)
}

#[cfg(windows)]
pub(crate) struct Job(*mut core::ffi::c_void);

#[cfg(windows)]
impl Job {
    pub(crate) fn attach_current(pid: u32) -> io::Result<Job> {
        use std::os::windows::ffi::OsStrExt;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn CreateJobObjectW(
                attrs: *const core::ffi::c_void,
                name: *const u16,
            ) -> *mut core::ffi::c_void;
            fn AssignProcessToJobObject(
                job: *mut core::ffi::c_void,
                process: *mut core::ffi::c_void,
            ) -> i32;
            fn GetCurrentProcess() -> *mut core::ffi::c_void;
            fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
        }
        let name: Vec<u16> = OsStr::new(&format!("Local\\blt-loop-session-{pid}"))
            .encode_wide()
            .chain([0])
            .collect();
        let handle = unsafe { CreateJobObjectW(std::ptr::null(), name.as_ptr()) };
        if handle.is_null() {
            return Err(io::Error::last_os_error());
        }
        if unsafe { AssignProcessToJobObject(handle, GetCurrentProcess()) } == 0 {
            let error = io::Error::last_os_error();
            unsafe { CloseHandle(handle) };
            return Err(error);
        }
        Ok(Job(handle))
    }
}

#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
        }
        unsafe { CloseHandle(self.0) };
    }
}

#[cfg(unix)]
pub(crate) fn stop_group(pid: u32) {
    use std::os::raw::c_int;
    unsafe extern "C" {
        fn kill(pid: c_int, sig: c_int) -> c_int;
    }
    let Ok(pid) = c_int::try_from(pid) else {
        return;
    };
    if pid <= 1 {
        return;
    }
    let group = -pid;
    unsafe { kill(group, 15) };
    for _ in 0..20 {
        if unsafe { kill(group, 0) } != 0 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    unsafe { kill(group, 9) };
}

#[cfg(windows)]
pub(crate) fn stop_group(pid: u32) {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenJobObjectW(access: u32, inherit: i32, name: *const u16) -> *mut core::ffi::c_void;
        fn TerminateJobObject(job: *mut core::ffi::c_void, code: u32) -> i32;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }
    const JOB_OBJECT_TERMINATE: u32 = 0x0008;
    if pid <= 1 {
        return;
    }
    let name: Vec<u16> = OsStr::new(&format!("Local\\blt-loop-session-{pid}"))
        .encode_wide()
        .chain([0])
        .collect();
    let handle = unsafe { OpenJobObjectW(JOB_OBJECT_TERMINATE, 0, name.as_ptr()) };
    if handle.is_null() {
        return;
    }
    unsafe { TerminateJobObject(handle, 1) };
    unsafe { CloseHandle(handle) };
}
