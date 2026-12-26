use rusqlite::{params, Connection, Result};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Book {
    pub id: i64,
    pub path: PathBuf,
    pub title: String,
    pub progress: f64 
}

pub fn create_tables(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS books (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            path TEXT UNIQUE,
            title TEXT NOT NULL UNIQUE,
            progress REAL NOT NULL DEFAULT 0.0,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )",
        [],
    )?;

    Ok(())
}

/// Initialize the db in the data dir
pub fn init_db() -> Result<Connection> {
    let db_path = dirs::data_local_dir()
        .expect("Data dir not found!")
        .join("simple-library")
        .join("progress.db");

    if let Some(parent) = db_path.parent() {
        fs::create_dir_all(parent)
            .expect("Failed to create a floder for the DB!");
    }

    let conn = Connection::open(db_path)?;

    create_tables(&conn)?;

    Ok(conn)
}

/// Updates the books list to relevant data
pub fn sync_books(conn: &mut Connection, paths: &Vec<PathBuf>) -> Result<()> {
    let tx = conn.transaction()?;

    for path in paths {
        let path_str = path.to_string_lossy();
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled");

        tx.execute(
            "INSERT OR IGNORE INTO books (path, title) VALUES (?1, ?2)",
            params![path_str, title]
        )?;
    }

    tx.commit()?;

    Ok(())
}

/// Returns all books for the db
pub fn get_all_books(conn: &Connection) -> Result<Vec<Book>> {
    let mut stmt = conn.prepare(
        "SELECT id, path, title, progress FROM books ORDER BY updated_at DESC, title ASC",
    )?;

    let book_iter = stmt.query_map([], |row| {
        let path_str: String = row.get(1)?;
        Ok(Book {
            id: row.get(0)?,
            path: PathBuf::from(path_str),
            title: row.get(2)?,
            progress: row.get(3)?
        })
    })?;

    book_iter.collect()
}

/// Updates the book progress
pub fn update_progress(conn: &Connection, book_id: i64, progress: f64) -> Result<()> {
    conn.execute(
        "UPDATE books SET progress = ?1, updated_at = CURRENT_TIMESTAMP WHERE id = ?2",
        params![progress, book_id]
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        create_tables(&conn).unwrap();
        conn 
    }

    #[test]
    fn add_new_books() {
        let mut conn = setup_test_db();
        
        let paths = vec![
            PathBuf::from("/books/dune.epub"),
            PathBuf::from("/books/hobbit.pdf")
        ];
        sync_books(&mut conn, &paths).unwrap();
        let books = get_all_books(&conn).unwrap();

        assert_eq!(books.len(), 2);

        assert!(books.iter().any(|b| 
            b.title == "dune" && 
            b.progress == 0.0));

        assert!(books.iter().any(|b| 
            b.title == "hobbit" && 
            b.progress == 0.0));
    }

    #[test]
    fn do_not_overwrite() {
        let mut conn = setup_test_db();
        
        let paths = vec![
            PathBuf::from("/books/dune.epub")
        ];

        sync_books(&mut conn, &paths).unwrap();
        let books = get_all_books(&conn).unwrap();

        update_progress(&conn, books[0].id, 50.0).unwrap();

        let new_paths = vec![
            PathBuf::from("/books/dune.epub"),
            PathBuf::from("/books/1984.fb2")
        ];

        sync_books(&mut conn, &new_paths).unwrap();
        let updated_books = get_all_books(&conn).unwrap();

        assert_eq!(updated_books.len(), 2);
        assert_eq!(updated_books.iter().find(|b| b.title == "dune").unwrap().progress, 50.0);
    }
}
