mod todo_item;
mod todo_list;

use std::io::{self, Write};
use todo_list::TodoList;

fn main() {
    let mut todo_list = TodoList::new();
    let mut input = String::new();

    loop {
        print!("Enter a new todo item (or 'exit' to quit): ");
        io::stdout().flush().unwrap();
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.eq_ignore_ascii_case("exit") {
            break;
        }

        if !input.is_empty() {
            todo_list.add_item(input.to_string());
            println!("Added: {}", input);
        }
    }
}
