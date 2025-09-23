mod todo;
mod storage;

use clap::{Parser, Subcommand};
use todo::Todo;
use storage::{load_todos, save_todos};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands{
    Add { text: String },
    List,
    Remove { id: usize },
    Toggle { id: usize }
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Add { text } => {
            let mut todos = load_todos();
            let id = todos.len() + 1;
            todos.push(Todo::new(id, text));
            save_todos(&todos);
            println!("Todo ditambahkan: {}", id);
        }
        Commands::List => {
            let todos = load_todos();
            if todos.is_empty() {
                println!("Tidak ada todo.");
                return;
            }

            println!("Daftar todo");
            for todo in todos {
                let status = if todo.done { "✅" } else { "⭕" };
                println!("{} {} {}", todo.id, status, todo.text);
            }
        }
        Commands::Remove { id } => {
            let mut todos = load_todos();
            if id == 0 || id > todos.len() {
                eprintln!("ID tidak valid: {}", id);
                return;
            }

            todos.retain(|t| t.id != id);
            for (i, todo) in todos.iter_mut().enumerate() {
                todo.id = i + 1;
            }

            save_todos(&todos);
            println!("Todo dengan ID {} dihapus.", id);
        }
        Commands::Toggle { id } => {
            let mut todos = load_todos();
            if let Some(index) = todos.iter_mut().position(|t| t.id == id){
                todos[index].toggle_done();
                save_todos(&todos);
                let status = if todos[index].done { "Selesai" } else { "Belum selesai" };
                println!("Todo ID {} ditandai sebagai {}", id, status);
            } else {
                eprintln!("Todo dengan ID {} tidak ditemukan.", id);
            }
        }
    }
}
