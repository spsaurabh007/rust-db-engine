use crate::repl::command::Command;
use crate::common::types::{Row, Table};
use crate::common::error::DbError;
use crate::storage;

/// Execute a parsed command against the table
pub fn execute(command: Command, table: &mut Table) {
    match command {
        Command::Insert(id, name, email) => {
            // Check for duplicate first
            if table.get(id).is_some() {
                println!("❌ Row with id={} already exists.", id);
                return;
            }
            let row = Row::new(id, &name, &email);
            match table.insert(row) {
                Ok(_) => {
                    storage::save(table).ok();
                    println!("✅ Inserted → id={} name={} email={}", id, name, email);
                }
                Err(DbError::RowTooLarge(size)) => {
                    println!("❌ Row too large: {} bytes", size);
                }
                Err(DbError::PageFull) => {
                    println!("❌ Page full — could not insert.");
                }
                Err(e) => println!("❌ Insert failed: {}", e),
            }
        }

        Command::Select(None) => {
            let rows = table.all_rows();
            if rows.is_empty() {
                println!("(empty table)");
            } else {
                println!("{:<6} {:<20} {}", "ID", "NAME", "EMAIL");
                println!("{}", "─".repeat(50));
                for row in rows {
                    println!("{:<6} {:<20} {}", row.id, row.name, row.email);
                }
            }
        }

        Command::Select(Some(id)) => {
            match table.get(id) {
                Some(row) => println!("id={} name={} email={}", row.id, row.name, row.email),
                None => println!("❌ No row found with id={}", id),
            }
        }

        Command::Delete(id) => {
            if table.delete(id) {
                storage::save(table).ok();
                println!("✅ Deleted row with id={}", id);
            } else {
                println!("❌ No row found with id={}", id);
            }
        }

        Command::Help => {
            println!("Commands:");
            println!("  insert <id> <name> <email>  → Insert a row");
            println!("  select                       → Show all rows");
            println!("  select <id>                  → Show one row");
            println!("  delete <id>                  → Delete a row");
            println!("  help                         → Show this help");
            println!("  exit / quit                  → Exit");
        }

        Command::Unknown(input) => {
            println!("❓ Unknown command: '{}'. Type 'help' for usage.", input);
        }

        Command::Exit => {}
    }
}
