use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Todo {
    pub id: usize,
    pub text: String,
    pub done: bool
}

impl Todo {
    pub fn new(id: usize, text: String) -> Self {
        Self {
            id, 
            text, 
            done: false
        }
    }

    pub fn toggle_done(&mut self){
        self.done = !self.done;
    }
}

