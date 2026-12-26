use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::PathBuf;
use std::sync::Mutex;

use retirement_core::date::CalendarDate;

use crate::model::{Plan, new_id};

pub struct Store {
    directory: PathBuf,
    _lock: File,
}

fn private_file() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.write(true).mode(0o600);
    options
}

impl Store {
    pub fn open() -> Result<Self, String> {
        let home = std::env::home_dir().ok_or("Could not locate your home directory.")?;
        let directory = home.join("Library/Application Support/Retirement Planner");
        let store = Self::at(directory)?;
        if let Ok(file) = private_file()
            .append(true)
            .create(true)
            .open(store.directory.join("app.jsonl"))
        {
            let subscriber = tracing_subscriber::fmt()
                .json()
                .with_writer(Mutex::new(file))
                .with_target(false)
                .finish();
            use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
            let filter = tracing_subscriber::filter::Targets::new()
                .with_target("retirement_app", tracing::Level::INFO);
            let _ = subscriber.with(filter).try_init();
        }
        Ok(store)
    }

    pub(crate) fn at(directory: PathBuf) -> Result<Self, String> {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&directory)
            .map_err(|e| format!("Cannot open the plan folder. {e}"))?;
        let lock = private_file()
            .create(true)
            .truncate(false)
            .open(directory.join(".lock"))
            .map_err(|e| format!("Cannot lock your plan. {e}"))?;
        lock.try_lock().map_err(|_| "Could not lock your plan. Close any other copy of Retirement Planner and reopen the app.")?;
        Ok(Self {
            directory,
            _lock: lock,
        })
    }

    pub fn read(&self, today: CalendarDate) -> Result<Plan, String> {
        let path = self.directory.join("plan.json");
        match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| {
                format!(
                    "Cannot read {}. Your file is unchanged. {e}",
                    path.display()
                )
            }),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Plan::empty(today)),
            Err(e) => Err(format!("Cannot open {}. {e}", path.display())),
        }
    }

    pub fn save(&self, plan: &Plan) -> io::Result<()> {
        let path = self.directory.join("plan.json");
        let temp = self.directory.join(format!(".{}.tmp", new_id()));
        let mut file = private_file().create_new(true).open(&temp)?;
        let publish = || -> io::Result<()> {
            serde_json::to_writer_pretty(&mut file, plan)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temp, &path)
        };
        let result = publish();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn reopens_a_saved_biweekly_payday_without_rewriting_the_plan() {
        let folder = std::env::temp_dir().join(new_id());
        let store = Store::at(folder.clone()).unwrap();
        let today = CalendarDate::new(2026, 12, 14).unwrap();
        let mut file = serde_json::to_value(Plan::example(today)).unwrap();
        let rule = &mut file["accounts"][0]["contributions"][0];
        rule["timing"] = serde_json::json!({"frequency": "biweekly"});
        rule["startDate"] = "2026-12-18".into();
        let bytes = serde_json::to_vec(&file).unwrap();
        let path = folder.join("plan.json");
        fs::write(&path, &bytes).unwrap();
        let plan = store.read(today).unwrap();
        assert_eq!(
            plan.accounts[0].contributions[0].timing,
            crate::model::Timing::Biweekly {}
        );
        assert!(plan.scenario(today).is_ok());
        assert_eq!(serde_json::to_value(plan).unwrap(), file);
        assert_eq!(fs::read(path).unwrap(), bytes);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn one_writer_and_private_persistent_plan() {
        let folder = std::env::temp_dir().join(new_id());
        let store = Store::at(folder.clone()).unwrap();
        assert!(Store::at(folder.clone()).is_err());
        let today = CalendarDate::new(2026, 12, 13).unwrap();
        let mut plan = store.read(today).unwrap();
        store.save(&plan).unwrap();
        plan.salary.annual_base = 120_000.;
        store.save(&plan).unwrap();
        drop(store);
        let store = Store::at(folder.clone()).unwrap();
        assert_eq!(store.read(today).unwrap(), plan);
        let path = folder.join("plan.json");
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
        fs::write(&path, b"broken").unwrap();
        assert!(store.read(today).is_err());
        assert_eq!(fs::read(&path).unwrap(), b"broken");
        fs::remove_dir_all(folder).unwrap();
    }
}
