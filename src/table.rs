use std::collections::HashMap;
use crate::row::Row;

pub struct Table{
    pub rows : HashMap<u32,Row>,
}

impl Table{
    pub fn new() -> Self{
        Table{
            rows: HashMap::new(),
        }
    }
}