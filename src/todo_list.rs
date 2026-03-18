use crate::todo_item::TodoItem;

pub struct TodoList {
    pub items: Vec<TodoItem>,
}

impl TodoList {
    pub fn new() -> Self {
        TodoList { items: Vec::new() }
    }

    pub fn add_item(&mut self, name: String) {
        self.items.push(TodoItem::new(name));
    }
}
