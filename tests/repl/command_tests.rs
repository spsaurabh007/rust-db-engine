use rust_db_engine::repl::command::{parse_command, Command};

#[test]
fn test_parse_insert_valid() {
    let cmd = parse_command("insert 1 Saurabh saurabh@gmail.com");
    if let Command::Insert(id, name, email) = cmd {
        assert_eq!(id, 1);
        assert_eq!(name, "saurabh");
        assert_eq!(email, "saurabh@gmail.com");
    } else {
        panic!("Expected Insert command");
    }
}

#[test]
fn test_parse_insert_invalid_id() {
    assert!(matches!(parse_command("insert abc name email"), Command::Unknown(_)));
}

#[test]
fn test_parse_select_all() {
    assert!(matches!(parse_command("select"), Command::Select(None)));
}

#[test]
fn test_parse_select_by_id() {
    assert!(matches!(parse_command("select 5"), Command::Select(Some(5))));
}

#[test]
fn test_parse_select_invalid_id() {
    assert!(matches!(parse_command("select abc"), Command::Unknown(_)));
}

#[test]
fn test_parse_delete_valid() {
    assert!(matches!(parse_command("delete 3"), Command::Delete(3)));
}

#[test]
fn test_parse_delete_invalid_id() {
    assert!(matches!(parse_command("delete abc"), Command::Unknown(_)));
}

#[test]
fn test_parse_exit() {
    assert!(matches!(parse_command("exit"), Command::Exit));
}

#[test]
fn test_parse_quit() {
    assert!(matches!(parse_command("quit"), Command::Exit));
}

#[test]
fn test_parse_help() {
    assert!(matches!(parse_command("help"), Command::Help));
}

#[test]
fn test_parse_unknown() {
    assert!(matches!(parse_command("foobar"), Command::Unknown(_)));
}

#[test]
fn test_parse_whitespace_trimmed() {
    assert!(matches!(parse_command("  select  "), Command::Select(None)));
}
