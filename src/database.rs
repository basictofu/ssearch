use anyhow::{Error, Result};
use rusqlite;
use rusqlite::{Connection, ffi::sqlite3_auto_extension};
use sqlite_vec::sqlite3_vec_init;

pub fn init_db() -> Result<Connection, Error> {
    unsafe {
        sqlite3_auto_extension(Some(std::mem::transmute(sqlite3_vec_init as *const ())));
    }
    let db = Connection::open_in_memory()?;
    db.execute(
        "CREATE VIRTUAL TABLE vec_items USING vec0(embedding float[64])",
        [],
    )?;
    Ok(db)
}
