mod command;
mod executor;
mod repl;
mod row;
mod storage;
mod table;
mod page;

///Starts main db engine
fn main() {
    repl::start();
}
