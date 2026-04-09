use rust_db_engine::row::Row;

#[test]
fn test_serialize() {
    let row = Row::new(1, "Saurabh", "saurabh@gmail.com");
    assert_eq!(row.serialize(), "1|Saurabh|saurabh@gmail.com\n");
}

#[test]
fn test_deserialize_valid() {
    let row = Row::deserialize("1|Saurabh|saurabh@gmail.com").unwrap();
    assert_eq!(row.id, 1);
    assert_eq!(row.name, "Saurabh");
    assert_eq!(row.email, "saurabh@gmail.com");
}

#[test]
fn test_deserialize_invalid_returns_none() {
    let result = Row::deserialize("bad_line");
    assert!(result.is_none());
}

#[test]
fn test_deserialize_empty_returns_none() {
    let result = Row::deserialize("");
    assert!(result.is_none());
}

#[test]
fn test_deserialize_too_many_parts_returns_none() {
    let result = Row::deserialize("1|Saurabh|email|extra");
    assert!(result.is_none());
}

#[test]
fn test_deserialize_invalid_id_returns_none() {
    let result = Row::deserialize("abc|Saurabh|email");
    assert!(result.is_none());
}

#[test]
fn test_serialize_deserialize_roundtrip() {
    let original = Row::new(42, "Alice", "alice@example.com");
    let serialized = original.serialize();
    let restored = Row::deserialize(serialized.trim()).unwrap();
    assert_eq!(restored.id, 42);
    assert_eq!(restored.name, "Alice");
    assert_eq!(restored.email, "alice@example.com");
}
