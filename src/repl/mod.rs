pub mod command;

use std::io::{self, BufRead, Write};
use crate::repl::command::{parse_command, Command};
use crate::query::executor;
use crate::common::types::Table;
use crate::storage;

pub fn start() {
    println!("🦀 RustDB v0.2 — Phase 2: Binary Page Storage");
    println!("Type 'help' for available commands.");
    println!("{}", "─".repeat(50));

    let mut table = Table::new();
    match storage::load(&mut table) {
        Ok(_) => println!("📂 Loaded {} page(s) from disk.\n", table.pool.num_pages()),
        Err(e) => println!("⚠️  Could not load data: {}\n", e),
    }

    let stdin = io::stdin();

    loop {
        print!("rustdb> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if stdin.lock().read_line(&mut input).is_err() {
            break;
        }

        if input.trim().is_empty() {
            continue;
        }

        let command = parse_command(&input);

        if let Command::Exit = command {
            println!("👋 Bye!");
            break;
        }

        executor::execute(command, &mut table);
    }
}
