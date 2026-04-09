use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};

use crate::row::Row;
use crate::table::Table;

pub const DATA_FILE: &str = "data.db";

///load existing data from data.db to memory 
pub fn load(table: &mut Table) -> io::Result<()> {
    let file = match File::open(DATA_FILE) {
        Ok(f) => f,
        Err(_) => return Ok(()),
    };

    let reader = BufReader::new(file);

    for line in reader.lines().flatten() {
        if let Some(row) = Row::deserialize(&line) {
            table.insert(row);
        }
    }

    Ok(())
}

/// Write entire Table back to data.db (full rewrite)
/// Phase 2 will replace this with page-level writes
pub fn save(table: &Table) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(DATA_FILE)?;

    for row in table.all_rows() {
        file.write_all(row.serialize().as_bytes())?;
    }

    Ok(())
}
