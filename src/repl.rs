use crate::command::{self, Command};
use std::io::{self, BufRead, Write};
use crate::executor;
use crate::storage;
use crate::table::Table;

///repl start to actively use commands 
pub fn start() {
    //intro
    println!("🦀 RustDB v0.1 — Phase 1: File Storage");
    println!("type 'help for avilable commands'");
    println!("{}", "_".repeat(50));

    //loading existing data from disc to memory
    let mut table = Table::new();
    match storage::load(&mut table) {
        Ok(_) => println!("Loaded {} rows from disk.", table.count()),
        Err(e) => println!("could not load data.db {}", e),
    }

    let stdin = io::stdin();

    loop {
        //initial promt
        print!("rustdb>");
        io::stdout().flush().unwrap();

        //reading input
        let mut input = String::new();
        if stdin.lock().read_line(&mut input).is_err() {
            break;
        }

        //skip empty lines
        if input.trim().is_empty() {
            continue;
        }

        let command = command::parse_command(&input);

        if let Command::Exit = command {
            println!("byee 😘");
            break;
        }

        executor::execute(command, &mut table);
    }
}
