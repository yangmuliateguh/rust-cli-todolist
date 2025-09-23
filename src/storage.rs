use std::fs;
use std::path::PathBuf;
use std::env;
use crate::todo::Todo;

pub fn get_data_dir() -> PathBuf {
    let base_path = env::var("TODO_DATA_DIR")
        .unwrap_or_else(|_| {
            println!("[INFO] ❗ TODO_DATA_DIR tidak di-set, fallback ke '.data'");
            ".data".to_string()
        });

    let mut path = PathBuf::from(base_path);
    path.push("todo-cli");

    println!("[DEBUG] 📁 Direktori data: {}", path.display());
    path
}

pub fn load_todos() -> Vec<Todo>{
    let path = get_data_dir().join("todos.json");
    println!("[DEBUG] 🔍 Mencoba baca dari: {}", path.display());
    if !path.exists() {
        println!("[DEBUG] ❌ File TIDAK DITEMUKAN di: {}", path.display());
        return vec![];
    }

    let data = fs::read_to_string(&path).expect("gagal membaca path todos");
    match serde_json::from_str::<Vec<Todo>>(&data) {
        Ok(todos) => {
            println!("[DEBUG] ✅ Berhasil baca {} todo.", todos.len());
            todos
        }
        Err(e) => {
            eprintln!("[ERROR] Gagal parsing JSON: {}", e);
            vec![]
        }
    }
}

pub fn save_todos(todos: &[Todo]) {
    let path = get_data_dir();
    fs::create_dir_all(&path).expect("gagal membuat direktori data");
    let data =serde_json::to_string_pretty(todos).expect("gagal serialisasi todos");
    fs::write(path.join("todos.json"), data).expect("gagal menyimpan todos");
}