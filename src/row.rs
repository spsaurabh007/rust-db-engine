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
}
