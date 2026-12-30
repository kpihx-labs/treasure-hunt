//! Native storage for the adventure engine's portable JSON documents.

use crate::game::adventure::{Configuration, Run, Scope, persistence::Rankings};
use fs2::FileExt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn platform() -> io::Result<Self> {
        let root = dirs::data_local_dir().ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "platform data directory unavailable",
            )
        })?;
        Ok(Self::at(root.join("treasure-hunt").join("adventure")))
    }

    pub fn at(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn save(&self, run: &Run) -> io::Result<()> {
        let directory = self.directory(run.scope())?;
        let json = run.save_json().map_err(io::Error::other)?;
        atomic_write(&directory.join("progress.json"), &json)
    }

    pub fn load(&self, config: &Configuration, seed: u64) -> io::Result<Option<Run>> {
        let scope = Scope {
            fingerprint: config.fingerprint().into(),
            seed,
        };
        let Some(json) = read_if_exists(&self.directory(&scope)?.join("progress.json"))? else {
            return Ok(None);
        };
        let run = config.restore(&json).map_err(invalid_data)?;
        if run.scope() != &scope {
            return Err(invalid_data("save scope mismatch"));
        }
        Ok(Some(run))
    }

    pub fn rankings(&self, scope: &Scope) -> io::Result<Rankings> {
        let path = self.directory(scope)?.join("scores.json");
        match read_if_exists(&path)? {
            Some(json) => Rankings::from_json(scope, &json).map_err(invalid_data),
            None => Ok(Rankings::new(scope.clone())),
        }
    }

    pub fn record(&self, run: &Run) -> io::Result<bool> {
        let directory = self.directory(run.scope())?;
        fs::create_dir_all(&directory)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(directory.join("scores.lock"))?;
        FileExt::lock_exclusive(&lock)?;
        let mut rankings = self.rankings(run.scope())?;
        let recorded = rankings.record(run).map_err(invalid_data)?;
        if recorded {
            let json = rankings.to_json().map_err(io::Error::other)?;
            atomic_write(&directory.join("scores.json"), &json)?;
        }
        Ok(recorded)
    }

    fn directory(&self, scope: &Scope) -> io::Result<PathBuf> {
        if scope.fingerprint.len() != 64
            || !scope.fingerprint.bytes().all(|c| c.is_ascii_hexdigit())
        {
            return Err(invalid_data("invalid configuration fingerprint"));
        }
        Ok(self
            .root
            .join(&scope.fingerprint)
            .join(scope.seed.to_string()))
    }
}

fn atomic_write(path: &Path, json: &str) -> io::Result<()> {
    let directory = path.parent().expect("store path has a parent");
    fs::create_dir_all(directory)?;
    let mut temporary = tempfile::NamedTempFile::new_in(directory)?;
    temporary.write_all(json.as_bytes())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(io::Error::from)?;
    Ok(())
}

fn read_if_exists(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(json) => Ok(Some(json)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn invalid_data(error: impl ToString) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error.to_string())
}
