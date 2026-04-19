mod common;
mod concurrency;
mod catalog;
mod index;
mod query;
mod repl;
mod server;
mod storage;

fn main() {
    repl::start();
}
