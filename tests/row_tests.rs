use rust_db_engine::row::Row;

// ─── Phase 1 Text Serialization ───────────────────────────────────────────────

#[test]
fn test_serialize_text() {
    let row = Row::new(1, "Saurabh", "saurabh@gmail.com");
    assert_eq!(row.serialize(), "1|Saurabh|saurabh@gmail.com\n");
}

#[test]
fn test_deserialize_text_valid() {
    let row = Row::deserialize("1|Saurabh|saurabh@gmail.com").unwrap();
    assert_eq!(row.id, 1);
    assert_eq!(row.name, "Saurabh");
    assert_eq!(row.email, "saurabh@gmail.com");
}

#[test]
fn test_deserialize_text_invalid_returns_none() {
    assert!(Row::deserialize("bad_line").is_none());
}

#[test]
fn test_deserialize_text_empty_returns_none() {
    assert!(Row::deserialize("").is_none());
}

#[test]
fn test_deserialize_text_too_many_parts_returns_none() {
    assert!(Row::deserialize("1|Saurabh|email|extra").is_none());
}

// ─── Phase 2 Binary Serialization ────────────────────────────────────────────

#[test]
fn test_to_bytes_length() {
    let row = Row::new(1, "Saurabh", "saurabh@gmail.com");
    let bytes = row.to_bytes();
    // 4 (id) + 2 (name_len) + 7 (name) + 2 (email_len) + 17 (email) = 32
    assert_eq!(bytes.len(), 32);
}

#[test]
fn test_to_bytes_id_is_first_4_bytes() {
    let row = Row::new(5, "Alice", "a@gmail.com");
    let bytes = row.to_bytes();
    let id = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    assert_eq!(id, 5);
}

#[test]
fn test_from_bytes_valid() {
    let original = Row::new(1, "Saurabh", "saurabh@gmail.com");
    let bytes = original.to_bytes();
    let restored = Row::from_bytes(&bytes).unwrap();
    assert_eq!(restored.id, 1);
    assert_eq!(restored.name, "Saurabh");
    assert_eq!(restored.email, "saurabh@gmail.com");
}

#[test]
fn test_from_bytes_invalid_returns_none() {
    let bad_bytes = vec![0u8; 2]; // too short
    assert!(Row::from_bytes(&bad_bytes).is_none());
}

#[test]
fn test_binary_roundtrip() {
    let original = Row::new(42, "Alice", "alice@example.com");
    let bytes = original.to_bytes();
    let restored = Row::from_bytes(&bytes).unwrap();
    assert_eq!(restored.id, 42);
    assert_eq!(restored.name, "Alice");
    assert_eq!(restored.email, "alice@example.com");
}

#[test]
fn test_binary_roundtrip_multiple_rows() {
    let rows = vec![
        Row::new(1, "Saurabh", "s@gmail.com"),
        Row::new(2, "Alice", "a@gmail.com"),
        Row::new(3, "Bob", "b@gmail.com"),
    ];
    for row in rows {
        let bytes = row.to_bytes();
        let restored = Row::from_bytes(&bytes).unwrap();
        assert_eq!(restored.id, row.id);
        assert_eq!(restored.name, row.name);
        assert_eq!(restored.email, row.email);
    }
}
