use std::env;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::process::exit;

struct Entry {
    args: Vec<Vec<u8>>,
    status: i32,
    stdout: Vec<u8>,
    stderr: Vec<u8>,
}

fn line(buf: &[u8], pos: &mut usize, what: &str) -> Result<Vec<u8>, String> {
    let end = buf[*pos..]
        .iter()
        .position(|b| *b == b'\n')
        .map(|i| *pos + i)
        .ok_or_else(|| format!("config: missing line for {what}"))?;
    let out = buf[*pos..end].to_vec();
    *pos = end + 1;
    Ok(out)
}

fn number(buf: &[u8], pos: &mut usize, what: &str) -> Result<i64, String> {
    let raw = line(buf, pos, what)?;
    String::from_utf8(raw)
        .ok()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| format!("config: bad number for {what}"))
}

fn field(buf: &[u8], pos: &mut usize, what: &str) -> Result<Vec<u8>, String> {
    let len = number(buf, pos, what)? as usize;
    let end = pos.checked_add(len).ok_or("config: field length")?;
    if buf.len() < end + 1 || buf[end] != b'\n' {
        return Err(format!("config: bad field for {what}"));
    }
    let out = buf[*pos..end].to_vec();
    *pos = end + 1;
    Ok(out)
}

fn parse(buf: &[u8]) -> Result<Vec<(String, Vec<Entry>)>, String> {
    if !buf.starts_with(b"BLTSTUB1\n") {
        return Err("config: bad magic".into());
    }
    let mut pos = 9;
    let count = number(buf, &mut pos, "tools")?;
    let mut tools = Vec::new();
    for _ in 0..count {
        let name = String::from_utf8(field(buf, &mut pos, "tool")?)
            .map_err(|_| "config: tool name is not UTF-8".to_string())?;
        let entries = number(buf, &mut pos, "entries")?;
        let mut list = Vec::new();
        for _ in 0..entries {
            let argc = number(buf, &mut pos, "args")?;
            let mut args = Vec::new();
            for _ in 0..argc {
                args.push(field(buf, &mut pos, "arg")?);
            }
            let status = number(buf, &mut pos, "status")? as i32;
            let stdout = field(buf, &mut pos, "stdout")?;
            let stderr = field(buf, &mut pos, "stderr")?;
            list.push(Entry {
                args,
                status,
                stdout,
                stderr,
            });
        }
        tools.push((name, list));
    }
    Ok(tools)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let mut args = env::args_os().peekable();
    let zero = args.next().unwrap_or_else(|| "stub".into());
    let name = Path::new(&zero)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "stub".into());
    if name == "stub"
        && args.len() == 3
        && args.peek().map(|arg| arg.as_os_str()) == Some(OsStr::new("--copy-executable"))
    {
        let source = args.nth(1).unwrap();
        let target = args.next().unwrap();
        if let Err(err) = fs::copy(source, target) {
            eprintln!("copy executable: {err}");
            exit(1);
        }
        return;
    }
    let args: Vec<Vec<u8>> = args.map(|a| a.as_encoded_bytes().to_vec()).collect();
    let dir = env::var("BLT_GOLDEN_STUB_DIR").unwrap_or_else(|_| ".".into());
    let dir = Path::new(&dir);
    let fail = |message: &str| -> ! {
        let mut bad = String::from("bad ");
        bad.push_str(&name);
        for arg in &args {
            bad.push(' ');
            bad.push_str(&hex(arg));
        }
        bad.push('\n');
        let _ = OpenOptions::new()
            .create(true)
            .append(true)
            .open(dir.join("bad"))
            .and_then(|mut f| f.write_all(bad.as_bytes()));
        eprintln!("stub: {name}: {message}");
        exit(3);
    };
    let raw = match fs::read(dir.join("cfg")) {
        Ok(raw) => raw,
        Err(e) => fail(&format!("cannot read config: {e}")),
    };
    let tools = match parse(&raw) {
        Ok(tools) => tools,
        Err(e) => fail(&e),
    };
    let Some((_, entries)) = tools.iter().find(|(tool, _)| tool == &name) else {
        fail("tool is not configured");
    };
    for (index, entry) in entries.iter().enumerate() {
        if entry.args != args {
            continue;
        }
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(dir.join(format!("used-{name}-{index}")))
        {
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => fail(&format!("cannot claim reply: {e}")),
        }
        let _ = io::stdout().write_all(&entry.stdout);
        let _ = io::stderr().write_all(&entry.stderr);
        exit(entry.status);
    }
    fail("unexpected arguments");
}
