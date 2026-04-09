pub enum Command {
    Insert(u32, String, String), //id,name,email
    Delete(u32),                 // id
    Select(Option<u32>),         //none then all else given id
    Help,
    Exit,
    Unknown(String), //store error msg
}

pub fn parse_command(input: &str) -> Command {
    let input = input.trim().to_lowercase();
    let tokens: Vec<&str> = input.splitn(5, ' ').collect();

    match tokens.as_slice() {
        ["insert", id, name, email] => {
            if let Ok(id) = id.parse::<u32>() {
                Command::Insert(id, name.to_string(), email.to_string())
            } else {
                Command::Unknown(format!("Invalid id: {}", id))
            }
        }
        ["select"] => Command::Select(None),
        ["select", id] => {
            if let Ok(id) = id.parse::<u32>() {
                Command::Select(Some(id))
            } else {
                Command::Unknown(format!("Invalid id: {}", id))
            }
        }
        ["delete", id] => {
            if let Ok(id) = id.parse::<u32>() {
                Command::Delete(id)
            } else {
                Command::Unknown(format!("Invalid id: {}", id))
            }
        }
        ["help"] => Command::Help,
        ["exit"] | ["quit"] => Command::Exit,
        _ => Command::Unknown(input.to_string()),
    }
}
