use std::path::Path;
use std::process::Command;

pub(crate) fn disable_git_maintenance(
    dir: &Path,
    mut git: impl FnMut() -> Command,
) -> Result<(), String> {
    let mut config = |args: &[&str]| {
        let out = git()
            .current_dir(dir)
            .args(["config", "--local"])
            .args(args)
            .output()
            .map_err(|e| format!("{}: git config {args:?}: {e}", dir.display()))?;
        if !out.status.success() {
            return Err(format!(
                "{}: git config {args:?}: {}",
                dir.display(),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
    };
    for (key, value) in [("maintenance.auto", "false"), ("gc.auto", "0")] {
        config(&[key, value])?;
    }
    for (key, expected) in [("maintenance.auto", "false"), ("gc.auto", "0")] {
        let actual = config(&["--get", key])?;
        if actual != expected {
            return Err(format!(
                "{}: git config {key}: expected {expected}, got {actual}",
                dir.display()
            ));
        }
    }
    Ok(())
}
