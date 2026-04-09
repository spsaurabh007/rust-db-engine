use rust_db_engine::command::{parse_command, Command};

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
    let cmd = parse_command("insert abc name email");
    assert!(matches!(cmd, Command::Unknown(_)));
}

#[test]
fn test_parse_select_all() {
    let cmd = parse_command("select");
    assert!(matches!(cmd, Command::Select(None)));
}

#[test]
fn test_parse_select_by_id() {
    let cmd = parse_command("select 5");
    assert!(matches!(cmd, Command::Select(Some(5))));
}

#[test]
fn test_parse_select_invalid_id() {
    let cmd = parse_command("select abc");
    assert!(matches!(cmd, Command::Unknown(_)));
}

#[test]
fn test_parse_delete_valid() {
    let cmd = parse_command("delete 3");
    assert!(matches!(cmd, Command::Delete(3)));
}

#[test]
fn test_parse_delete_invalid_id() {
    let cmd = parse_command("delete abc");
    assert!(matches!(cmd, Command::Unknown(_)));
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
fn test_parse_empty_input() {
    assert!(matches!(parse_command(""), Command::Unknown(_)));
}

#[test]
fn test_parse_whitespace_trimmed() {
    let cmd = parse_command("  select  ");
    assert!(matches!(cmd, Command::Select(None)));
}
