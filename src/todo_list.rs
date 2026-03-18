use crate::todo_item::TodoItem;
use serde::{Serialize, Deserialize};
use std::fs;

#[derive(Serialize, Deserialize, Debug)]
pub struct TodoList {
    pub items: Vec<TodoItem>,
}

impl TodoList {
    pub fn add_item(&mut self, name: String) {
        self.items.push(TodoItem::new(name));
    }

    pub fn save_to_file(&self, filename: &str) {
        let json = serde_json::to_string_pretty(&self).unwrap();
        fs::write(filename, json).expect("Không thể ghi file");
    }

    pub fn load_from_file(filename: &str) -> Self {
        if let Ok(data) = fs::read_to_string(filename) {
            serde_json::from_str(&data).unwrap_or(TodoList { items: Vec::new() })
        } else {
            TodoList { items: Vec::new() } // Nếu file chưa tồn tại, tạo mới
        }
    }
}
