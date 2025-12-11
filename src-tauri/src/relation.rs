use serde::{Deserialize, Serialize};

use crate::person::Person;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Relation {
    FatherAndChild,
    MotherAndChild,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RelationShip {
    ParentAndChild(Person, Relation),
}