use crate::row::Row;
use std::collections::HashMap;

///structure for row of table as key value 
pub struct Table {
    pub rows: HashMap<u32, Row>,
}
///table impl
impl Table {
    ///constructor
    pub fn new() -> Self {
        Table {
            rows: HashMap::new(),
        }
    }

    ///used to INSERT row into table
    pub fn insert(&mut self, row: Row) -> bool {
        if self.rows.contains_key(&row.id) {
            return false; //duplicate id
        }
        self.rows.insert(row.id, row);
        true
    }

    ///DELETE row with id from table
    pub fn delete(&mut self, id: u32) -> bool {
        self.rows.remove(&id).is_some()
    }
    ///get row from table with id
    pub fn get(&self, id: u32) -> Option<&Row> {
        self.rows.get(&id)
    }

    ///get all rows from table
    pub fn all_rows(&self) -> Vec<&Row> {
        let mut rows: Vec<&Row> = self.rows.values().collect();

        rows.sort_by_key(|k| k.id);

        rows
    }
    ///get count of rows in table
    pub fn count(&self) -> usize{
        self.rows.len()
    }
}
