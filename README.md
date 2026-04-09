# 🦀 RustDB — A SQL Database Engine Built from Scratch in Rust

> A ground-up implementation of a relational database engine in Rust — built for deep learning of both systems programming and database internals.

---

## 🎯 Why This Project Exists

Most developers use databases every day but never understand what happens beneath the surface. This project exists to answer questions like:

- How does a database actually store data on disk?
- What happens when you type `SELECT * FROM users`?
- How do indexes make queries fast?
- What does ACID really mean at the code level?

RustDB is built **phase by phase** — starting from a simple file-based store and growing into a fully queryable SQL engine with transactions, indexing, and a wire protocol.

---

## 🗺️ Roadmap

| Phase | Feature | Status |
|-------|---------|--------|
| **Phase 1** | File-based storage, in-memory HashMap, REPL | ✅ Conpleted |
| **Phase 2** | Page-based binary storage, Buffer Pool Manager | 🔜 In Progress |
| **Phase 3** | B-Tree index, fast lookups by primary key | 🔜 Planned |
| **Phase 4** | SQL Lexer → Parser → AST, `CREATE TABLE`, dynamic schema | 🔜 Planned |
| **Phase 5** | Query Planner + Executor (SELECT, INSERT, UPDATE, DELETE) | 🔜 Planned |
| **Phase 6** | Transactions, WAL (Write-Ahead Log), crash recovery | 🔜 Planned |
| **Phase 7** | Client/Server over TCP, wire protocol | 🔜 Planned |

---

## 🏗️ Architecture Overview

```
┌─────────────────────────────────────┐
│            REPL / Client            │  ← User types commands
└─────────────────┬───────────────────┘
                  │
┌─────────────────▼───────────────────┐
│           Command Parser            │  ← Tokenize & parse input
└─────────────────┬───────────────────┘
                  │
┌─────────────────▼───────────────────┐
│           Query Executor            │  ← Run the command
└──────┬──────────────────────┬───────┘
       │                      │
┌──────▼──────┐        ┌──────▼──────┐
│    Table    │        │   Storage   │  ← In-memory + disk
│  (HashMap)  │        │  (data.db)  │
└─────────────┘        └─────────────┘
                              │
                       ┌──────▼──────┐
                       │     Row     │  ← Serialize / Deserialize
                       └─────────────┘
```

> Each phase adds a new layer — nothing gets thrown away, only built upon.

---

## 📁 Project Structure

```
rust-db-engine/
│
├── Cargo.toml              ← Project metadata and dependencies
├── data.db                 ← Auto-created on first insert (flat file, Phase 1)
│
└── src/
    ├── main.rs             ← Entry point — boots the REPL
    ├── repl.rs             ← Input loop, prompt, dispatches commands
    ├── command.rs          ← Command enum + parse_command()
    ├── row.rs              ← Row struct, serialize(), deserialize()
    ├── table.rs            ← In-memory table (HashMap<u32, Row>)
    ├── storage.rs          ← Disk I/O — load/save data.db
    └── executor.rs         ← Business logic — insert, select, delete
```

### Analogy to Spring Boot (for Java developers)

| Spring Boot | RustDB |
|---|---|
| `@RestController` | `repl.rs` |
| `@Service` | `executor.rs` |
| `@Repository` | `storage.rs` |
| `@Entity` | `row.rs` |
| DTO | `command.rs` |

---

## 🚀 Getting Started

### Prerequisites

- Rust (install via [rustup](https://rustup.rs))

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

Verify:
```bash
rustc --version
cargo --version
```

### Run the Project

```bash
git clone https://github.com/spsaurabh007/rust-db-engine.git
cd rust-db-engine
cargo run
```

---

## 💻 Usage (Phase 1 Commands)

```
🦀 RustDB v0.1 — Phase 1: File Storage
Type 'help' for available commands.
──────────────────────────────────────────────────
📂 Loaded 0 row(s) from disk.

rustdb> help
```

| Command | Description | Example |
|---|---|---|
| `insert <id> <name> <email>` | Insert a new row | `insert 1 Saurabh saurabh@gmail.com` |
| `select` | Show all rows | `select` |
| `select <id>` | Show a specific row | `select 1` |
| `delete <id>` | Delete a row by id | `delete 1` |
| `help` | Show available commands | `help` |
| `exit` / `quit` | Exit the REPL | `exit` |

### Example Session

```
rustdb> insert 1 Saurabh saurabh@gmail.com
✅ Inserted → id=1 name=Saurabh email=saurabh@gmail.com

rustdb> insert 2 Alice alice@example.com
✅ Inserted → id=2 name=Alice email=alice@example.com

rustdb> select
ID     NAME                 EMAIL
──────────────────────────────────────────────────
1      Saurabh              saurabh@gmail.com
2      Alice                alice@example.com

rustdb> select 1
id=1 name=Saurabh email=saurabh@gmail.com

rustdb> delete 2
✅ Deleted row with id=2

rustdb> exit
👋 Bye!
```

Data **persists across sessions** — restart and your rows are still there.

---

## 💾 How Data is Stored (Phase 1)

In Phase 1, data is stored as a plain text file `data.db` in the project root:

```
1|Saurabh|saurabh@gmail.com
2|Alice|alice@example.com
3|Bob|bob@example.com
```

Each line is a row serialized as `id|name|email`. When the REPL starts, the entire file is loaded into a `HashMap<u32, Row>` in memory. Every insert or delete rewrites the full file.

> ⚠️ This is intentionally simple. Phase 2 replaces this with **binary page files** — the same format real databases like PostgreSQL use.

---

## 🦀 Rust Concepts Practiced

| Concept | Where |
|---|---|
| `struct` | `Row`, `Table` |
| `enum` | `Command` |
| Pattern matching (`match`) | `executor.rs`, `command.rs` |
| Ownership & borrowing | `&mut Table` passed into executor |
| `Option<T>` | `deserialize()`, `Select(Option<u32>)` |
| `Result<T, E>` | File I/O error handling in `storage.rs` |
| `HashMap` | In-memory table storage |
| Modules (`mod`) | Each file is a separate module |
| `impl` blocks | Methods on `Row` and `Table` |
| `String` vs `&str` | Throughout the codebase |

---

## 📚 Learning Resources

| Resource | Link |
|---|---|
| The Rust Book (free, official) | https://doc.rust-lang.org/book |
| Rustlings (hands-on exercises) | https://github.com/rust-lang/rustlings |
| Database Internals (book) | Alex Petrov |
| CMU 15-445 (free DB course) | https://15445.courses.cs.cmu.edu |
| SQLite source code | https://sqlite.org/src |
| toydb (Rust DB to read) | https://github.com/erikgrinaker/toydb |

---

## 🧠 Design Decisions

**Why a flat file in Phase 1?**
Real databases use binary page files (4KB or 8KB blocks). A flat text file is used in Phase 1 to keep the focus on Rust fundamentals and project structure — not storage format complexity. Phase 2 introduces proper pages.

**Why HashMap for in-memory storage?**
A `HashMap<u32, Row>` gives O(1) insert/lookup by id — perfect for Phase 1. Phase 3 replaces this with a B-Tree, which also supports range queries and ordered scans.

**Why hardcoded Row (id, name, email)?**
Phase 1 uses a fixed schema to avoid the complexity of dynamic types. Phase 4 introduces a `Schema` + dynamic `ColumnValue` enum driven by `CREATE TABLE` SQL.

---

## 🤝 Author

**Saurabh** — Java backend developer learning Rust and database internals from the ground up.

- GitHub: [@spsaurabh007](https://github.com/spsaurabh007)

---

## 📄 License

MIT License — free to use, fork, and learn from.
