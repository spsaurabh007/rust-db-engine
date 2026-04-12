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
| **Phase 1** | File-based storage, in-memory HashMap, REPL | ✅ Complete |
| **Phase 2** | Binary page storage, Slotted pages, Buffer Pool Manager | ✅ Complete |
| **Phase 3** | B-Tree index, fast O(log n) lookups by primary key | 🔜 Planned |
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
└─────────────────┬───────────────────┘
                  │
┌─────────────────▼───────────────────┐
│              Table                  │  ← Coordinates pages + pool
└──────┬──────────────────────┬───────┘
       │                      │
┌──────▼──────┐        ┌──────▼──────────┐
│ Buffer Pool │        │   Page (4KB)    │
│ (8 frames)  │        │ [header][slots] │
│             │        │ [row data]      │
└──────┬──────┘        └─────────────────┘
       │
┌──────▼──────┐
│   data.db   │  ← Binary pages on disk
│ (binary)    │
└─────────────┘
```

---

## 📁 Project Structure

```
rust-db-engine/
│
├── Cargo.toml              ← Project metadata and dependencies
├── data.db                 ← Binary page file (auto-created on first insert)
│
├── src/
│   ├── main.rs             ← Entry point — boots the REPL
│   ├── lib.rs              ← Exposes all modules for tests
│   ├── repl.rs             ← Input loop, prompt, dispatches commands
│   ├── command.rs          ← Command enum + parse_command()
│   ├── row.rs              ← Row struct, text + binary serialization
│   ├── table.rs            ← Coordinates buffer pool + page operations
│   ├── storage.rs          ← Flush dirty pages to disk
│   ├── page.rs             ← 4KB slotted page layout (NEW in Phase 2)
│   └── buffer_pool.rs      ← Buffer Pool Manager, frames, eviction (NEW in Phase 2)
│
└── tests/
    ├── row_tests.rs         ← Text + binary serialization tests
    ├── page_tests.rs        ← Page layout, insert, read, delete tests
    ├── table_tests.rs       ← Table operations tests
    ├── command_tests.rs     ← Command parsing tests
    └── integration_tests.rs ← Full workflow tests
```

### Analogy to Spring Boot (for Java developers)

| Spring Boot | RustDB |
|---|---|
| `@RestController` | `repl.rs` |
| `@Service` | `executor.rs` |
| `@Repository` | `storage.rs` |
| `@Entity` | `row.rs` |
| DTO | `command.rs` |
| Connection Pool | `buffer_pool.rs` |
| Tablespace / Datafile | `data.db` |

### Analogy to Oracle (for Oracle/PLSQL developers)

| Oracle | RustDB |
|---|---|
| DB Block (`db_block_size`) | `Page` (4KB) |
| Block Header | `HEADER` (16 bytes) |
| Row Directory | Slot array |
| Free Space Pointer | `free_offset` |
| Buffer Cache | `BufferPool` |
| Dirty Buffer | `is_dirty = true` |
| DBWR process | `flush_all()` |
| Datafile (`.dbf`) | `data.db` |
| Deleted row (pre-VACUUM) | `slot length = 0` |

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

> ⚠️ If upgrading from Phase 1 — delete the old `data.db` first:
> ```bash
> rm -f data.db && cargo run
> ```
> Phase 1 used plain text. Phase 2 uses binary pages. They are incompatible.

---

## 💻 Usage

```
🦀 RustDB v0.2 — Phase 2: Binary Page Storage
Type 'help' for available commands.
──────────────────────────────────────────────────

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

---

## 💾 How Data is Stored

### Phase 1 vs Phase 2

| | Phase 1 | Phase 2 |
|---|---|---|
| Format | Plain text | Binary bytes |
| I/O unit | Full file rewrite | 4096 byte pages |
| Memory | `HashMap<u32, Row>` | Buffer Pool (8 frames) |
| Row encoding | `"1\|Saurabh\|email\n"` | Fixed + variable length bytes |
| Disk layout | Sequential lines | Pages at fixed offsets |

### Binary Page Layout (Phase 2)

```
data.db (one file, all pages packed sequentially)
┌──────────────────┬──────────────────┬──────────────────┐
│     Page 0       │     Page 1       │     Page 2       │
│   bytes 0─4095   │  bytes 4096─8191 │ bytes 8192─12287 │
└──────────────────┴──────────────────┴──────────────────┘

Inside each Page (4096 bytes):
┌────────────────┬──────────┬──────────┬──────────────┬───────────────┐
│ HEADER (16b)   │  Slot 0  │  Slot 1  │  FREE SPACE  │ Row 1 │ Row 0 │
│ page_id        │  4 bytes │  4 bytes │              │       │       │
│ num_slots      │          │          │              │       │       │
│ free_offset    │   ↓ slots grow down │              │ rows grow up ↑ │
└────────────────┴──────────┴──────────┴──────────────┴───────────────┘

Row binary format:
[id: 4 bytes][name_len: 2 bytes][name bytes][email_len: 2 bytes][email bytes]

Slot (4 bytes — just a pointer to the row):
[data_offset: 2 bytes][data_length: 2 bytes]
```

Jumping to any page is instant — no scanning needed:
```
page_id × 4096 = exact byte offset in data.db
```

---

## 🧪 Running Tests

```bash
# Run all tests (single threaded — required due to shared data.db)
rm -f data.db && cargo test -- --test-threads=1

# Run specific test files
cargo test --test page_tests
cargo test --test row_tests
cargo test --test integration_tests
```

> ⚠️ Tests must run single-threaded because they share `data.db`. Parallel execution causes race conditions between tests.

---

## 🦀 Rust Concepts Practiced

| Concept | Where |
|---|---|
| `struct` | `Row`, `Table`, `Page`, `BufferPool`, `Frame` |
| `enum` | `Command` |
| Pattern matching (`match`) | `executor.rs`, `command.rs` |
| Ownership & borrowing | `&mut Table`, `&Page` references |
| `Option<T>` | `insert_row()`, `read_row()`, `get()` |
| `Result<T, E>` | File I/O in `storage.rs`, `buffer_pool.rs` |
| Fixed arrays `[u8; N]` | `Page.data` — 4096 byte fixed block |
| Byte manipulation | `to_le_bytes()`, `from_le_bytes()`, `copy_from_slice()` |
| Range indexing `[a..b]` | Reading/writing specific byte ranges in a page |
| `HashMap` | `page_table` in `BufferPool` |
| `Vec<u8>` | Row binary serialization |
| Modules (`mod`) | Each file is a separate module |
| `impl` blocks | Methods on all structs |
| Type casting (`as`) | `page_id as u64`, `slot_index as usize` |

---

## 📚 Learning Resources

| Resource | Link |
|---|---|
| The Rust Book (free, official) | https://doc.rust-lang.org/book |
| Rustlings (hands-on exercises) | https://github.com/rust-lang/rustlings |
| Database Internals — Alex Petrov | Book |
| CMU 15-445 (free DB course) | https://15445.courses.cs.cmu.edu |
| SQLite File Format | https://www.sqlite.org/fileformat.html |
| toydb (Rust DB to read) | https://github.com/erikgrinaker/toydb |

---

## 🧠 Design Decisions

**Why 4096 bytes per page?**
Matches the OS memory page size and common disk sector sizes — reads and writes align perfectly with hardware, minimising I/O overhead. Same default as SQLite.

**Why slotted page layout?**
Rows have variable length (names/emails differ in size). The slot directory gives each row a fixed 4-byte index entry pointing to where the actual variable-length data lives. Slots grow down, row data grows up — they meet in the middle when the page is full.

**Why mark deleted rows with `length=0` instead of removing them?**
Removing bytes from the middle of a page requires shifting everything — expensive. Setting `length=0` is instant O(1). Space is reclaimed during a future VACUUM operation — same as PostgreSQL.

**Why Buffer Pool with 8 frames?**
Databases never read/write single bytes — always full pages. The Buffer Pool caches recently used pages in memory to avoid repeated disk I/O. 8 frames is minimal for Phase 2 — Phase 3 introduces proper LRU eviction.

**Why always evict frame 0?**
Simple strategy for Phase 2. Phase 3 replaces this with LRU (Least Recently Used) eviction — the same algorithm Oracle Buffer Cache uses.

**Why hardcoded Row (id, name, email)?**
Phase 2 keeps a fixed schema to focus on storage format complexity. Phase 4 introduces a dynamic `Schema` + `ColumnValue` enum driven by `CREATE TABLE` SQL.

---

## 🤝 Author

**Saurabh** — Java/Oracle backend developer learning Rust and database internals from the ground up.

- GitHub: [@spsaurabh007](https://github.com/spsaurabh007)

---

## 📄 License

MIT License — free to use, fork, and learn from.