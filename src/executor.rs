use crate::{
    command::Command,
    row::Row,
    storage,
    table::Table,
};

pub fn execute(command: Command, table: &mut Table) {
    match command {
        Command::Insert(id, name, email) => {
            let row: Row = Row::new(id, &name, &email);

            if table.insert(row) {
                match storage::save(table) {
                    Ok(_) => println!("Row inserted sucessfully"),
                    Err(e) => println!("Failed to insert row : {}", e),
                }
            } else {
                println!("Row with given id: {} already exists", id);
            }
        }
        Command::Select(None) => {
            let rows = table.all_rows();
            if rows.is_empty() {
                println!("empty table");
            } else {
                println!("{:<6}{:<20}{}", "ID", "NAME", "EMAIL");
                println!("{}", "_".repeat(50));

                for row in rows {
                    println!("{:<6}{:<20}{}", row.id, row.name, row.email);
                }
            }
        }
        Command::Select(Some(id)) => match table.get(id) {
            Some(row) => println!("id={} name={} email={}", row.id, row.name, row.email),
            None => println!("❌ No row found with id={}", id),
        },

        Command::Delete(id) => {
            if table.delete(id) {
                match storage::save(table) {
                    Ok(_) => println!("✅ Deleted row with id={}", id),
                    Err(e) => println!("❌ Delete ok but failed to save to disk: {}", e),
                }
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
