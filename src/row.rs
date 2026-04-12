use std::u32;

#[derive(Debug)]

//custom row type let us see how this works later on will movw to user defined for creating tables
pub struct Row {
    pub id: u32,
    pub name: String,
    pub email: String,
}

impl Row {
    ///constructor
    pub fn new(id: u32, name: &str, email: &str) -> Self {
        Row {
            id,
            name: name.to_string(),
            email: email.to_string(),
        }
    }

    ///used to serialize into format like 86|saurabh|saurabh@rust.com
    /// to save in disc as a string
    pub fn serialize(&self) -> String {
        format!("{}|{}|{}\n", self.id, self.name, self.email)
    }
    ///used to deserialize to load in memory with format of class
    /// ie: {id:86,name:saurabh,email:saurabh@rust.com,}
    pub fn deserialize(line: &str) -> Option<Row> {
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() != 3 {
            return None;
        }

        let id = parts[0].parse::<u32>().ok()?;
        Some(Row::new(id, parts[1], parts[2]))
    }

    ///phase 2 adding binary serialization
    /// Format: [id: 4 bytes][name_len: 2 bytes][name bytes][email_len: 2 bytes][email bytes]
    pub fn to_bytes(&self) -> Vec<u8> {
        let name_bytes = self.name.as_bytes();
        let email_bytes = self.email.as_bytes();

        let mut buf = Vec::new();

        buf.extend_from_slice(&self.id.to_le_bytes());

        buf.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(name_bytes);

        buf.extend_from_slice(&(email_bytes.len() as u16).to_le_bytes());
        buf.extend_from_slice(email_bytes);

        buf
    }
    ///BINARY DESERIALISATION
    pub fn from_bytes(bytes: &[u8]) -> Option<Row> {
        if bytes.len() < 8 {
            return None;
        }
        let mut pos = 0;
        // id is 4 bytes
        let id = u32::from_le_bytes(bytes[pos..pos + 4].try_into().ok()?);
        pos += 4;

        // read name len 2 bytes then name
        let name_len = u16::from_le_bytes(bytes[pos..pos + 2].try_into().ok()?) as usize;
        pos += 2;
        if pos + name_len > bytes.len() {
            return None;
        }
        let name = String::from_utf8(bytes[pos..pos + name_len].to_vec()).ok()?;

        pos += name_len;

        // read email len 2 bytes then email
        let email_len = u16::from_le_bytes(bytes[pos..pos + 2].try_into().ok()?) as usize;
        pos += 2;
        if pos + email_len > bytes.len() {
            return None;
        }
        let email = String::from_utf8(bytes[pos..pos + email_len].to_vec()).ok()?;

        Some(Row::new(id, &name, &email))

    }
}
