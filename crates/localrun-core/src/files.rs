use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A file in the folder where LocalRun keeps its data.
pub fn data_file(name: &str) -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("LocalRun").join(name))
}

/// Writes a file that only the user can read, for what holds tokens.
pub fn write_private(path: &Path, text: &[u8]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let draft = path.with_extension("tmp");
    let _ = std::fs::remove_file(&draft);
    let mut file = create_private(&draft)?;
    file.write_all(text)?;
    file.sync_all()?;
    std::fs::rename(draft, path)
}

/// Creates an empty file that only the user can read. It fails when it exists.
pub fn create_private(path: &Path) -> io::Result<File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(path)
}
