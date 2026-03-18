use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "todo")]
#[command(about = "Ứng dụng quản lý Todo siêu tốc", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    // Mở menu lặp để tạo nhiều Todo
    Create,
    // Xem toàn bộ danh sách Todo
    Read,
    // Cập nhật trạng thái hoặc tên của Todo
    Update {
        name: String,
        #[arg(long)]
        toggle_check: bool,
        #[arg(long)]
        rename: Option<String>,
    },
    // Xóa một Todo theo tên
    Delete {
        name: String,
    },
}
