#[derive(Debug)]

//custom row type let us see how this works later on will movw to user defined for creating tables
pub struct Row{
    pub id: u32,
    pub name: String,
    pub email: String,
}

impl Row{

    //constructor
    pub fn new(id:u32, name: &str, email: &str) -> Self {

        Row{
            id,
            name: name.to_string(),
            email: email.to_string(),
        }

    }

}
