use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Person {
    pub id: i32,
    pub name: String,
    pub age: i32,
    pub address: String,
    pub gender: String,
}

impl Person {
    pub fn new(id: i32, name: String, age: i32, address: String, gender: String) -> Person {
        Person {
            id,
            name,
            age,
            address,
            gender,
        }
    }
}