use std::env;
use std::path::{Path, PathBuf};

use tokio::process::Command;

/// Apps opened from the desktop do not get the PATH of the terminal.
const EXTRA_FOLDERS: [&str; 3] = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"];

pub fn find(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        .chain(EXTRA_FOLDERS.iter().map(PathBuf::from))
        .chain(
            env::home_dir()
                .into_iter()
                .flat_map(|home| [home.join(".docker/bin"), home.join(".local/bin")]),
        )
        .map(|folder| folder.join(&file))
        .find(|candidate| candidate.is_file())
}

/// Runs a program that must not outlive LocalRun, even if LocalRun crashes: its input closes with us, and then the shell stops it.
#[cfg(unix)]
pub fn guarded(program: &Path) -> Command {
    const SCRIPT: &str = r#"
exec 3<&0
"$@" </dev/null 3<&- &
program=$!
(cat <&3; kill $program) >/dev/null 2>&1 &
exec 3<&-
wait $program
"#;
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", SCRIPT, "localrun"])
        .arg(program)
        .env("PATH", search_path());
    command
}

#[cfg(not(unix))]
pub fn guarded(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.env("PATH", search_path());
    command
}

/// Some programs need others, such as Node.
fn search_path() -> std::ffi::OsString {
    let path = env::var_os("PATH").unwrap_or_default();
    let folders = env::split_paths(&path).chain(EXTRA_FOLDERS.iter().map(PathBuf::from));
    env::join_paths(folders).unwrap_or(path)
}

#[cfg(all(test, unix))]
mod tests {
    use std::process::Stdio;
    use std::time::Duration;

    use tokio::time::timeout;

    use super::*;

    #[tokio::test]
    async fn stops_the_program_when_its_input_closes() {
        let mut child = guarded(Path::new("/bin/sleep"))
            .arg("30")
            .stdin(Stdio::piped())
            .spawn()
            .unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert!(child.try_wait().unwrap().is_none());
        drop(child.stdin.take());
        assert!(timeout(Duration::from_secs(3), child.wait()).await.is_ok());
    }
}
