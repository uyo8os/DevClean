use crate::scanner::Summary;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("无法访问本地数据库，请检查可用空间或目录权限")]
    Sql(#[from] rusqlite::Error),
    #[error("本地记录格式不兼容")]
    Invalid,
}
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    pub theme: String,
    pub threads: usize,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            threads: 2,
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<()> {
        if (1..=8).contains(&self.threads)
            && matches!(self.theme.as_str(), "system" | "light" | "dark")
        {
            Ok(())
        } else {
            Err(Error::Invalid)
        }
    }
}
pub fn init(c: &mut Connection) -> Result<()> {
    c.execute_batch("PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;")?;
    let tx = c.transaction()?;
    match tx.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? {
        0 => tx.execute_batch(include_str!("schema.sql"))?,
        1 => (),
        _ => return Err(Error::Invalid),
    }
    tx.execute_batch("UPDATE scan_tasks SET status='interrupted' WHERE status='running';
 DELETE FROM scan_tasks WHERE started<unixepoch()-90*86400 OR id NOT IN (SELECT id FROM scan_tasks ORDER BY id DESC LIMIT 100);")?;
    tx.commit()?;
    Ok(())
}
pub fn settings(c: &Connection) -> Result<Settings> {
    let raw: Option<String> = c
        .query_row(
            "SELECT value FROM app_settings WHERE key='preferences'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    let s: Settings = raw
        .map(|v| serde_json::from_str(&v))
        .transpose()
        .map_err(|_| Error::Invalid)?
        .unwrap_or_default();
    s.validate()?;
    Ok(s)
}
pub fn save(c: &Connection, s: &Settings) -> Result<()> {
    s.validate()?;
    c.execute(
        "INSERT OR REPLACE INTO app_settings VALUES ('preferences',?)",
        [serde_json::to_string(s).map_err(|_| Error::Invalid)?],
    )?;
    Ok(())
}
pub fn finish(c: &mut Connection, id: i64, status: &str, summary: Option<&Summary>) -> Result<()> {
    let tx = c.transaction()?;
    tx.execute(
        "UPDATE scan_tasks SET status=? WHERE id=?",
        params![status, id],
    )?;
    if let Some(s) = summary {
        tx.execute(
            "INSERT INTO scan_snapshots(id,summary) VALUES (?,?)",
            params![id, serde_json::to_string(s).map_err(|_| Error::Invalid)?],
        )?;
        for g in &s.groups {
            tx.execute(
                "INSERT INTO scan_entries VALUES(?,?,?)",
                params![id, g.name, g.bytes],
            )?;
        }
    }
    tx.commit()?;
    Ok(())
}
pub fn history(c: &Connection) -> Result<Vec<Summary>> {
    let mut q = c.prepare("SELECT summary FROM scan_snapshots ORDER BY id DESC LIMIT 100")?;
    q.query_map([], |r| r.get::<_, String>(0))?
        .map(|s| serde_json::from_str(&s?).map_err(|_| Error::Invalid))
        .collect()
}

pub fn spool() -> Result<Connection> {
    let db = Connection::open_in_memory()?;
    db.execute_batch("PRAGMA temp_store=FILE; PRAGMA temp.cache_size=-8192;
 CREATE TEMP TABLE files(id INTEGER PRIMARY KEY,identity BLOB UNIQUE,path TEXT,category TEXT,size INTEGER,allocated INTEGER,modified INTEGER);
 CREATE INDEX temp.file_order ON files(size DESC,id);
 CREATE INDEX temp.group_order ON files(category,size DESC,id);")?;
    Ok(db)
}
#[derive(Serialize)]
pub struct Row {
    id: i64,
    path: String,
    category: String,
    size: i64,
    allocated: Option<i64>,
    modified: i64,
}
#[derive(Serialize)]
pub struct Page {
    pub count: i64,
    pub rows: Vec<Row>,
}
pub fn page(db: &Connection, category: Option<String>, before: i64, offset: u32) -> Result<Page> {
    let filter = if category.is_some() {
        "category=?1 AND modified<=?2"
    } else {
        "?1 IS NULL AND modified<=?2"
    };
    let count = db.query_row(
        &format!("SELECT count(*) FROM files WHERE {filter}"),
        params![category, before],
        |r| r.get(0),
    )?;
    let mut q=db.prepare(&format!("SELECT id,path,category,size,allocated,modified FROM files WHERE {filter} ORDER BY size DESC,id LIMIT 100 OFFSET ?3"))?;
    let rows = q
        .query_map(params![category, before, offset], |r| {
            Ok(Row {
                id: r.get(0)?,
                path: r.get(1)?,
                category: r.get(2)?,
                size: r.get(3)?,
                allocated: r.get(4)?,
                modified: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Page { count, rows })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_and_recovery() {
        let mut db = Connection::open_in_memory().unwrap();
        init(&mut db).unwrap();
        db.execute(
            "INSERT INTO scan_tasks(scope,status) VALUES('all','running')",
            [],
        )
        .unwrap();
        save(
            &db,
            &Settings {
                theme: "dark".into(),
                threads: 4,
            },
        )
        .unwrap();
        init(&mut db).unwrap();
        assert_eq!(settings(&db).unwrap().threads, 4);
        assert_eq!(
            db.query_row("SELECT status FROM scan_tasks", [], |r| r
                .get::<_, String>(0))
                .unwrap(),
            "interrupted"
        );
        assert!(
            save(
                &db,
                &Settings {
                    theme: "bad".into(),
                    threads: 0
                }
            )
            .is_err()
        )
    }
}
