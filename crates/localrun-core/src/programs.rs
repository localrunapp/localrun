use std::env;
use std::path::PathBuf;

/// Apps opened from the desktop do not get the PATH of the terminal.
const EXTRA_FOLDERS: [&str; 3] = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin"];

pub fn find(name: &str) -> Option<PathBuf> {
    let file = format!("{name}{}", env::consts::EXE_SUFFIX);
    let path = env::var_os("PATH").unwrap_or_default();
    env::split_paths(&path)
        .chain(EXTRA_FOLDERS.iter().map(PathBuf::from))
        .chain(env::home_dir().map(|home| home.join(".docker/bin")))
        .map(|folder| folder.join(&file))
        .find(|candidate| candidate.is_file())
}
