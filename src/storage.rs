use std::{
    fs::{self, OpenOptions},
    io::{self, ErrorKind, Write as _},
    path::PathBuf,
};

use crate::state::GameState;

static STORAGE_DIR_NAME: &str = "resolution-w5-antimatter-dimensions";
static SAVES_DIR_NAME: &str = "saves";
static MAIN_SAVE_FILENAME: &str = "main.sav";

/// A struct abstracting the directory this program will use to store
/// all its save files.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SavesDir(PathBuf);

impl SavesDir {
    /// Get the abstraction of the saves directory.
    ///
    /// # Eager
    /// This will attempt to create the directory (recursively) if nonexistent.
    fn new() -> io::Result<Self> {
        let data_dir = dirs::data_dir().ok_or(io::Error::new(
            io::ErrorKind::Unsupported,
            "The data directory is not defined for this platform.",
        ))?;
        let storage_dir = data_dir.join(STORAGE_DIR_NAME);
        let saves_dir = storage_dir.join(SAVES_DIR_NAME);

        fs::create_dir_all(&saves_dir)?;

        Ok(Self(saves_dir))
    }

    /// Get the abstraction of the main save file.
    ///
    /// # Lazy
    /// This will not perform any I/O operations.
    #[must_use]
    fn main_save_file(&self) -> SaveFile {
        SaveFile(self.0.join(MAIN_SAVE_FILENAME))
    }
}

/// A struct abstracting a save file that may or may not exist yet.
#[derive(Clone, Debug, PartialEq, Eq)]
struct SaveFile(PathBuf);

impl SaveFile {
    const HEADER: [u8; 61] = *b"RustResolutionWeek5TUIAntimatterDimensionsSaveFileFormatV001:";
    const FOOTER: [u8; 14] = *b":EndOfSaveFile";

    /// Overwrites this file with a game state, attempting to
    /// do things automatically when possible.
    fn save(&self, state: &GameState) -> io::Result<()> {
        let mut bytes = Vec::with_capacity(Self::HEADER.len() + Self::FOOTER.len());

        std::io::Write::write_all(&mut bytes, Self::HEADER.as_slice())?;
        cbor4ii::serde::to_writer(&mut bytes, state)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        std::io::Write::write_all(&mut bytes, Self::FOOTER.as_slice())?;

        let tmp_file_path = self.0.with_added_extension("tmp");
        let old_file_path = self.0.with_added_extension("old");
        let mut tmp_file = OpenOptions::new()
            .append(false)
            .create(true)
            .truncate(true)
            .write(true)
            .open(&tmp_file_path)?;

        tmp_file.write_all(&bytes)?;

        tmp_file.flush()?;
        tmp_file.sync_data()?;
        drop(tmp_file);

        match fs::copy(&self.0, &old_file_path) {
            Ok(_) => (),
            Err(e) if e.kind() == ErrorKind::NotFound => (),
            Err(e) => return Err(e),
        }

        fs::rename(tmp_file_path, &self.0)?;

        Ok(())
    }

    /// Reads the file and parses it if it exists, otherwise returns
    /// `Ok(None)`.
    fn load(&self) -> io::Result<Option<GameState>> {
        let res = fs::read(&self.0);

        let bytes = match res {
            Ok(b) => b,
            Err(e) => {
                if e.kind() == io::ErrorKind::NotFound {
                    return Ok(None);
                }

                return Err(e);
            }
        };

        if !bytes.starts_with(Self::HEADER.as_slice()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "savefile doesn't begin with header",
            ));
        }

        if !bytes.ends_with(Self::FOOTER.as_slice()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "savefile doesn't end with footer",
            ));
        }

        let cbor = bytes
            .get(Self::HEADER.len()..bytes.len() - Self::FOOTER.len())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "savefile has no inner contents")
            })?;

        cbor4ii::serde::from_slice::<GameState>(cbor)
            .map(Some)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

/// # Blocks
/// This should be run in a separate thread.
pub(crate) fn save(state: &GameState) -> io::Result<()> {
    let dir = SavesDir::new()?;
    dir.main_save_file().save(state)
}

/// # Blocks
/// This should be run in a separate thread.
pub(crate) fn load() -> io::Result<Option<GameState>> {
    let dir = SavesDir::new()?;
    dir.main_save_file().load()
}
