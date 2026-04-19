use rust_db_engine::common::types::Row;

// ─── Text Serialization ───────────────────────────────────────────────────────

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
fn test_deserialize_text_invalid() {
    assert!(Row::deserialize("bad_line").is_none());
}

#[test]
fn test_deserialize_text_empty() {
    assert!(Row::deserialize("").is_none());
}

#[test]
fn test_deserialize_too_many_parts() {
    assert!(Row::deserialize("1|name|email|extra").is_none());
}

// ─── Binary Serialization ─────────────────────────────────────────────────────

#[test]
fn test_to_bytes_length() {
    let row = Row::new(1, "Saurabh", "saurabh@gmail.com");
    let bytes = row.to_bytes();
    // 4 (id) + 2 (name_len) + 7 (Saurabh) + 2 (email_len) + 17 (email) = 32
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
fn test_from_bytes_invalid() {
    assert!(Row::from_bytes(&[0u8; 2]).is_none());
}

#[test]
fn test_binary_roundtrip() {
    let original = Row::new(42, "Alice", "alice@example.com");
    let restored = Row::from_bytes(&original.to_bytes()).unwrap();
    assert_eq!(restored.id, 42);
    assert_eq!(restored.name, "Alice");
    assert_eq!(restored.email, "alice@example.com");
}

#[test]
fn test_byte_size() {
    let row = Row::new(1, "Saurabh", "saurabh@gmail.com");
    // 4 + 2 + 7 + 2 + 17 = 32
    assert_eq!(row.byte_size(), 32);
}
