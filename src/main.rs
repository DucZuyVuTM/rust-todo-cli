mod todo_item;
mod todo_list;
mod commands;

use std::io::{self, Write};
use clap::Parser;
use commands::{Cli, Commands};
use colored::*;

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut result = String::new();
    io::stdin().read_line(&mut result).expect("Lỗi đọc");
    result.trim().to_string()
}

fn main() {
    let cli = Cli::parse();
    let filename = "tasks.json";
    
    let mut todo_list = todo_list::TodoList::load_from_file(filename);

    match &cli.command {
        Commands::Create => {
            println!("--- Chế độ tạo Todo (Gõ 'exit' để thoát) ---");
            loop {
                let task = input("Nhập tên công việc: ");
                if task == "exit" { break; }
                todo_list.add_item(task);
                println!("✅ Đã thêm!");
            }
        }

        Commands::Read => {
            println!("{}", "--- Danh sách Todo ---".cyan().bold());
            
            if todo_list.items.is_empty() {
                println!("{}", "Danh sách đang trống!".yellow());
            }

            for (i, item) in todo_list.items.iter().enumerate() {
                let index = (i + 1).to_string().bright_black();
                
                if item.completed {
                    let status = "[v]".green().bold();
                    let name = item.name.green();
                    println!("{}. {} {}", index, status, name);
                } else {
                    let status = "[ ]".red().bold();
                    let name = item.name.white();
                    println!("{}. {} {}", index, status, name);
                }
            }
        }

        Commands::Update { name, toggle_check, rename } => {
            if let Some(item) = todo_list.items.iter_mut().find(|i| i.name == *name) {
                if *toggle_check { item.completed = !item.completed; }
                if let Some(new_name) = rename { item.name = new_name.clone(); }
                println!("✅ Đã cập nhật '{}'", name);
            } else {
                println!("❌ Không tìm thấy công việc tên: {}", name);
            }
        }

        Commands::Delete => {
            println!("--- Chế độ xóa Todo (Gõ 'exit' để thoát) ---");
            loop {
                let task = input("Nhập tên công việc: ");
                if task == "exit" { break; }
                todo_list.items.retain(|i| i.name != task);
                println!("🗑️ Đã xóa '{}' (nếu tồn tại)", task);
            }
        }
    }

    if !matches!(cli.command, Commands::Read) {
        todo_list.save_to_file(filename);
    }
}
