use crate::library::Repository;
use crate::preferences::{Global, Library};
use chrono::{DateTime, SubsecRound, Utc};
use cpui::Appearance;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{BufWriter, Write};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

#[derive(Debug, PartialEq)]
pub enum Error {
    Storage,
    Read,
    Invalid,
    Empty,
    Version,
    Write,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Archive {
    schema_version: i64,
    exported_at: DateTime<Utc>,
    repositories: Vec<Repository>,
}

pub fn now() -> DateTime<Utc> {
    // Version 1 archives use whole-second ISO 8601 timestamps.
    Utc::now().trunc_subsecs(0)
}

const UPSERT: &str = "INSERT INTO repositories (id, record) VALUES (?1, ?2)
    ON CONFLICT(id) DO UPDATE SET record = excluded.record";

pub struct Store(Connection);

impl Store {
    pub fn open() -> Result<Self, Error> {
        let dir = dirs::data_local_dir()
            .ok_or(Error::Storage)?
            .join("StarMagpie-Rust");
        fs::create_dir_all(&dir).map_err(|_| Error::Storage)?;
        let db = Connection::open(dir.join("library.sqlite3")).map_err(|_| Error::Storage)?;
        Self::init(db)
    }

    pub(crate) fn init(db: Connection) -> Result<Self, Error> {
        // The search and category rules run in memory. Keep one v1 record per GitHub ID.
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS repositories (
                id INTEGER PRIMARY KEY, record TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS settings (
                name TEXT PRIMARY KEY, value TEXT NOT NULL
            );",
        )
        .map_err(|_| Error::Storage)?;
        Ok(Self(db))
    }

    fn account_path(&self, id: u64) -> Result<PathBuf, Error> {
        let dir = self
            .0
            .path()
            .and_then(|file| Path::new(file).parent())
            .ok_or(Error::Storage)?;
        Ok(dir.join("accounts").join(format!("{id}.sqlite3")))
    }

    pub fn open_account(&self, id: u64, create: bool) -> Result<Self, Error> {
        let path = self.account_path(id)?;
        let mut flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE;
        if create {
            fs::create_dir_all(path.parent().unwrap()).map_err(|_| Error::Storage)?;
            flags |= rusqlite::OpenFlags::SQLITE_OPEN_CREATE;
        }
        Self::init(Connection::open_with_flags(path, flags).map_err(|_| Error::Storage)?)
    }

    pub fn delete_account(&self, id: u64) -> Result<(), Error> {
        let file = self.account_path(id)?;
        // Connections are closed before removal. Delete only this database's files.
        for suffix in ["-journal", "-wal", "-shm", ""] {
            let mut path = file.clone().into_os_string();
            path.push(suffix);
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err(Error::Storage),
            }
        }
        Ok(())
    }

    pub fn read_json<T: serde::de::DeserializeOwned + Default>(
        &self,
        key: &str,
    ) -> Result<T, Error> {
        match self.setting(key)? {
            None => Ok(T::default()),
            Some(value) => serde_json::from_str(&value).map_err(|_| Error::Storage),
        }
    }

    pub fn write_json(&self, key: &str, value: &impl Serialize) -> Result<(), Error> {
        self.set_setting(
            key,
            &serde_json::to_string(value).map_err(|_| Error::Storage)?,
        )
    }

    pub fn global(&self) -> Result<Global, Error> {
        let mut prefs: Global = self.read_json("global")?;
        prefs.language = match self.setting("language")?.as_deref() {
            Some("en-US") => "en-US",
            Some("zh-CN") => "zh-CN",
            _ => "",
        };
        prefs.appearance = match self.setting("appearance")?.as_deref() {
            Some("light") => Appearance::Light,
            Some("dark") => Appearance::Dark,
            _ => Appearance::System,
        };
        Ok(prefs)
    }

    pub fn save_global(&self, prefs: &Global) -> Result<(), Error> {
        let appearance = match prefs.appearance {
            Appearance::Light => "light",
            Appearance::Dark => "dark",
            Appearance::System => "system",
        };
        let tx = self.0.unchecked_transaction().map_err(|_| Error::Storage)?;
        self.set_setting("language", prefs.language)?;
        self.set_setting("appearance", appearance)?;
        self.write_json("global", prefs)?;
        tx.commit().map_err(|_| Error::Storage)
    }

    pub fn preferences(&self) -> Result<Library, Error> {
        let mut prefs: Library = self.read_json("library")?;
        prefs.sidebar_width = prefs.sidebar_width.clamp(220., 280.);
        Ok(prefs)
    }

    pub fn setting(&self, name: &str) -> Result<Option<String>, Error> {
        self.0
            .query_row(
                "SELECT value FROM settings WHERE name = ?1",
                [name],
                |row| row.get(0),
            )
            .optional()
            .map_err(|_| Error::Storage)
    }

    // Reserve the one-time attempt before macOS can ask for access. It survives
    // sign-out, account removal and preference resets. No token data belongs here.
    pub fn begin_swift_sign_in(&self) -> Result<bool, Error> {
        self.0
            .execute(
                "INSERT INTO settings (name, value) VALUES ('swift_sign_in_attempted', '1')
             ON CONFLICT(name) DO NOTHING",
                [],
            )
            .map(|inserted| inserted == 1)
            .map_err(|_| Error::Storage)
    }

    pub fn set_setting(&self, name: &str, value: &str) -> Result<(), Error> {
        self.0
            .execute(
                "INSERT INTO settings (name, value) VALUES (?1, ?2)
            ON CONFLICT(name) DO UPDATE SET value = excluded.value",
                [name, value],
            )
            .map_err(|_| Error::Storage)?;
        Ok(())
    }

    pub fn load(&self) -> Result<Vec<Repository>, Error> {
        Self::records(&self.0)
    }

    fn records(db: &Connection) -> Result<Vec<Repository>, Error> {
        let mut stmt = db
            .prepare("SELECT record FROM repositories")
            .map_err(|_| Error::Storage)?;
        let records = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|_| Error::Storage)?;
        records
            .map(|row| {
                let text = row.map_err(|_| Error::Storage)?;
                serde_json::from_str(&text).map_err(|_| Error::Storage)
            })
            .collect()
    }

    pub fn save(&self, repo: &Repository) -> Result<(), Error> {
        let record = serde_json::to_string(repo).map_err(|_| Error::Storage)?;
        self.0
            .execute(UPSERT, params![repo.id, record])
            .map_err(|_| Error::Storage)?;
        Ok(())
    }

    pub fn remove(&self, id: i64) -> Result<(), Error> {
        self.0
            .execute("DELETE FROM repositories WHERE id = ?1", [id])
            .map_err(|_| Error::Storage)?;
        Ok(())
    }

    // Only the result of a complete paginated sync belongs here. Use the local
    // fields as they are at commit time, including edits made during the fetch.
    pub fn sync(&mut self, remote: Vec<Repository>) -> Result<DateTime<Utc>, Error> {
        let tx = self.0.transaction().map_err(|_| Error::Storage)?;
        let mut local: HashMap<_, _> = Self::records(&tx)?
            .into_iter()
            .map(|repo| (repo.id, repo))
            .collect();
        // A repository can cross a page boundary while GitHub's list is changing.
        let mut records: HashMap<_, _> = remote.into_iter().map(|repo| (repo.id, repo)).collect();
        for repo in records.values_mut() {
            if let Some(saved) = local.remove(&repo.id) {
                repo.manual_category_id = saved.manual_category_id;
                repo.notes = saved.notes;
                repo.last_viewed_at = saved.last_viewed_at;
            }
        }
        Self::upsert_all(&tx, records.into_values())?;
        let mut delete = tx
            .prepare("DELETE FROM repositories WHERE id = ?1")
            .map_err(|_| Error::Storage)?;
        for id in local.keys() {
            delete.execute([id]).map_err(|_| Error::Storage)?;
        }
        drop(delete);
        let synced_at = now();
        tx.execute(
            "INSERT OR REPLACE INTO settings (name, value) VALUES ('last_sync', ?1)",
            [serde_json::to_string(&synced_at).map_err(|_| Error::Storage)?],
        )
        .map_err(|_| Error::Storage)?;
        tx.commit().map_err(|_| Error::Storage)?;
        Ok(synced_at)
    }

    fn upsert_all(
        db: &Connection,
        repos: impl IntoIterator<Item = Repository>,
    ) -> Result<(), Error> {
        let mut stmt = db.prepare(UPSERT).map_err(|_| Error::Storage)?;
        for repo in repos {
            let record = serde_json::to_string(&repo).map_err(|_| Error::Invalid)?;
            stmt.execute(params![repo.id, record])
                .map_err(|_| Error::Storage)?;
        }
        Ok(())
    }

    pub fn import(&mut self, path: &Path) -> Result<usize, Error> {
        let data = fs::read(path).map_err(|_| Error::Read)?;
        if data.is_empty() {
            return Err(Error::Empty);
        }
        let archive: Archive = serde_json::from_slice(&data).map_err(|_| Error::Invalid)?;
        if archive.schema_version != 1 {
            return Err(Error::Version);
        }
        let tx = self.0.transaction().map_err(|_| Error::Storage)?;
        let count = archive.repositories.len();
        Self::upsert_all(&tx, archive.repositories)?;
        tx.commit().map_err(|_| Error::Storage)?;
        Ok(count)
    }

    pub fn export(&self, path: &Path) -> Result<(), Error> {
        if !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            return Err(Error::Write);
        }
        let mut repositories = self.load()?;
        for repo in &mut repositories {
            repo.created_at = repo.created_at.trunc_subsecs(0);
            repo.updated_at = repo.updated_at.trunc_subsecs(0);
            repo.pushed_at = repo.pushed_at.map(|date| date.trunc_subsecs(0));
            repo.starred_at = repo.starred_at.map(|date| date.trunc_subsecs(0));
            repo.last_viewed_at = repo.last_viewed_at.map(|date| date.trunc_subsecs(0));
        }
        repositories.sort_by(|a, b| a.full_name.cmp(&b.full_name));
        let archive = Archive {
            schema_version: 1,
            exported_at: now(),
            repositories,
        };
        let dir = path.parent().ok_or(Error::Write)?;
        let file = NamedTempFile::new_in(dir).map_err(|_| Error::Write)?;
        {
            let mut writer = BufWriter::new(file.as_file());
            serde_json::to_writer_pretty(&mut writer, &archive).map_err(|_| Error::Write)?;
            writer.flush().map_err(|_| Error::Write)?;
        }
        file.persist(path).map_err(|_| Error::Write)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Filter, Sort, UNCATEGORIZED};
    use chrono::Timelike;
    use tempfile::tempdir;

    const V1_EXPORT: &str = include_str!("../tests/archive-v1.json");

    #[test]
    fn v1_archive_round_trip_and_merge() {
        let dir = tempdir().unwrap();
        let db = dir.path().join("library.sqlite3");
        let file = dir.path().join("archive.json");
        let mut store = Store::init(Connection::open(&db).unwrap()).unwrap();
        fs::write(&file, V1_EXPORT).unwrap();
        store.import(&file).unwrap();
        let mut archive: Archive = serde_json::from_str(V1_EXPORT).unwrap();
        let mut repo = archive.repositories.remove(0);
        assert_eq!(repo.id, 5_000_000_001);
        assert_eq!(repo.category(), "productivity");
        repo.notes = "edited".into();
        repo.manual_category_id = Some(UNCATEGORIZED.into());
        store.save(&repo).unwrap();
        drop(store);

        let mut store = Store::init(Connection::open(db).unwrap()).unwrap();
        assert!(store.load().unwrap().contains(&repo));
        let mut other = archive.repositories[0].clone();
        other.notes = "last".into();
        archive.repositories.push(other.clone());
        fs::write(&file, serde_json::to_vec(&archive).unwrap()).unwrap();
        store.import(&file).unwrap();
        store.export(&file).unwrap();
        let json = fs::read_to_string(file).unwrap();
        assert!(json.contains("\"htmlURL\""));
        assert!(json.contains("\"ownerAvatarURL\""));
        let exported: Archive = serde_json::from_str(&json).unwrap();
        assert_eq!(exported.repositories, vec![repo, other]);
        assert_eq!(exported.exported_at.nanosecond(), 0);
    }

    #[test]
    fn failed_import_leaves_library_unchanged() {
        let dir = tempdir().unwrap();
        let file = dir.path().join("archive.json");
        let mut store = Store::init(Connection::open_in_memory().unwrap()).unwrap();
        fs::write(&file, V1_EXPORT).unwrap();
        store.import(&file).unwrap();
        let original = store.load().unwrap();
        let mut archive: Archive = serde_json::from_str(V1_EXPORT).unwrap();
        archive.repositories[0].notes = "changed".into();
        archive.schema_version = 2;
        fs::write(&file, serde_json::to_vec(&archive).unwrap()).unwrap();
        assert_eq!(store.import(&file), Err(Error::Version));
        fs::write(&file, V1_EXPORT.replace("2024-01-01", "invalid")).unwrap();
        assert_eq!(store.import(&file), Err(Error::Invalid));

        // Fail after the first write, so this also checks transaction rollback.
        store
            .0
            .execute_batch(
                "CREATE TRIGGER reject_second BEFORE UPDATE ON repositories
            WHEN NEW.id = 2 BEGIN SELECT RAISE(ABORT, 'test'); END;",
            )
            .unwrap();
        archive.schema_version = 1;
        fs::write(&file, serde_json::to_vec(&archive).unwrap()).unwrap();
        assert_eq!(store.import(&file), Err(Error::Storage));
        assert_eq!(store.load().unwrap(), original);
    }

    #[test]
    fn full_sync_merges_by_id_and_keeps_settings() {
        let mut store = Store::init(Connection::open_in_memory().unwrap()).unwrap();
        store.set_setting("appearance", "dark").unwrap();
        let mut repos = serde_json::from_str::<Archive>(V1_EXPORT)
            .unwrap()
            .repositories;
        for repo in &repos {
            store.save(repo).unwrap();
        }

        let local = repos.remove(0);
        let mut renamed = local.clone();
        renamed.name = "renamed".into();
        renamed.full_name = "octocat/renamed".into();
        renamed.notes.clear();
        renamed.manual_category_id = None;
        renamed.last_viewed_at = None;
        let mut new = renamed.clone();
        new.id = 42;
        store
            .sync(vec![renamed.clone(), renamed, new.clone()])
            .unwrap();

        let rows = store.load().unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.contains(&new));
        let updated = rows.iter().find(|repo| repo.id == local.id).unwrap();
        assert_eq!(updated.name, "renamed");
        assert_eq!(updated.manual_category_id, local.manual_category_id);
        assert_eq!(updated.notes, local.notes);
        assert_eq!(updated.last_viewed_at, local.last_viewed_at);
        store.remove(new.id).unwrap();
        assert_eq!(store.load().unwrap().len(), 1);
        assert!(
            store
                .read_json::<Option<DateTime<Utc>>>("last_sync")
                .unwrap()
                .is_some()
        );
        assert_eq!(
            store.setting("appearance").unwrap().as_deref(),
            Some("dark")
        );
    }

    #[test]
    fn filters_respect_categories_notes_and_sort_order() {
        let mut repos = serde_json::from_str::<Archive>(V1_EXPORT)
            .unwrap()
            .repositories;
        let mut filter = Filter {
            query: "CPUI  备注".into(),
            language: Some("Rust".into()),
            category: Some("productivity"),
            ..Filter::default()
        };
        assert_eq!(filter.results(&repos), [0]);
        repos[0].manual_category_id = None;
        assert_eq!(repos[0].category(), "desktop");
        assert!(filter.results(&repos).is_empty());
        filter = Filter {
            sort: Sort::Starred,
            ..Filter::default()
        };
        for ascending in [true, false] {
            filter.ascending = ascending;
            assert_eq!(filter.results(&repos), [0, 1]);
        }
        repos[1].pushed_at = None;
        filter.sort = Sort::Updated;
        assert_eq!(filter.results(&repos), [0, 1]);
        filter.sort = Sort::Name;
        assert_eq!(filter.results(&repos), [1, 0]);
        filter.sort = Sort::Stars;
        assert_eq!(filter.results(&repos), [0, 1]);
    }
}
