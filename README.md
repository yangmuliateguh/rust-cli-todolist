Tentu! Berikut adalah **README.md** profesional dan ringkas yang menggambarkan proyek CLI Todo List kamu — **tanpa menyebut logging, tanpa dependensi tambahan, murni fokus pada logika dan struktur yang telah kita bangun bersama**.

---

# 📋 Rust CLI Todo List

> Aplikasi Command-Line Interface (CLI) sederhana untuk mengelola daftar tugas (todo) harian, dibangun dengan bahasa pemrograman **Rust**.  
> Simpel, cepat, dan menyimpan data secara lokal dalam format JSON.

---

## ✨ Fitur

- ✅ Tambah todo baru  
- ✅ Lihat semua todo  
- ✅ Hapus todo berdasarkan ID  
- ✅ Toggle status todo (selesai / belum selesai)  
- ✅ Data disimpan persisten di file lokal (`todos.json`)  
- ✅ Lokasi penyimpanan bisa dikonfigurasi via environment variable `TODO_DATA_DIR`  
- ✅ Tidak memerlukan database — cukup file JSON biasa

---

## 🚀 Cara Menjalankan

### 1. Clone atau buat proyek

Jika kamu membuat dari awal:

```bash
cargo new todo-cli
cd todo-cli
```

### 2. Tambahkan dependensi di `Cargo.toml`

```toml
[dependencies]
clap = { version = "4.5", features = ["derive"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
dirs = "5.0"
```

### 3. Set environment variable (opsional)

Tentukan lokasi penyimpanan data todo:

```powershell
# Di PowerShell (Windows)
$env:TODO_DATA_DIR="D:/path/ke/folder/kamu"
```

Jika tidak diset, data akan disimpan di folder `.data` di direktori proyek.

> 💡 Pastikan folder tujuan **ada** dan **bisa ditulis**.

### 4. Jalankan aplikasi

```bash
# Tambah todo
cargo run -- add "Belajar Rust"

# Lihat semua todo
cargo run -- list

# Toggle status todo (ID 1)
cargo run -- toggle 1

# Hapus todo (ID 2)
cargo run -- remove 2
```

---

## 📂 Struktur Proyek

```
src/
├── main.rs          → CLI parser dan routing perintah
├── storage.rs       → Penyimpanan & pembacaan data todo (file JSON)
└── todo.rs          → Definisi struct Todo dan logikanya
```

---

## 📄 Format Data

Data disimpan dalam file `todos.json` di lokasi:

- Jika `TODO_DATA_DIR` diset → `{TODO_DATA_DIR}/todo-cli/todos.json`
- Jika tidak → `./.data/todo-cli/todos.json`

Contoh isi file:

```json
[
  {
    "id": 1,
    "text": "Belajar Rust",
    "done": false
  },
  {
    "id": 2,
    "text": "Buat CLI App",
    "done": true
  }
]
```

---

## 🧩 Struktur Data

### `Todo` (di `todo.rs`)

```rust
pub struct Todo {
    pub id: usize,
    pub text: String,
    pub done: bool,
}
```

---

## 🎯 Tujuan Proyek Ini

Proyek ini dibuat untuk:

- Belajar dasar-dasar Rust: ownership, struct, file I/O, CLI parsing
- Membangun aplikasi nyata yang berguna sehari-hari
- Memahami manajemen state dan penyimpanan data sederhana
- Menjadi fondasi untuk pengembangan fitur lanjutan (TUI, sync, kategori, dll)

---

## 🛠️ Contoh Penggunaan

```bash
cargo run -- add "Beli susu"
cargo run -- add "Push ke GitHub"
cargo run -- list
# Output:
# 1 ⭕ Beli susu
# 2 ⭕ Push ke GitHub

cargo run -- toggle 1
cargo run -- list
# Output:
# 1 ✅ Beli susu
# 2 ⭕ Push ke GitHub

cargo run -- remove 2
```

---

## 📌 Catatan Penting

- ID todo di-generate otomatis berdasarkan urutan.
- Setelah hapus todo, ID akan diperbarui agar tetap berurutan.
- Tidak ada validasi duplikat — kamu bisa tambah todo dengan teks yang sama.
- Aplikasi ini 100% lokal — tidak ada jaringan atau cloud.

---

## 📜 Lisensi

MIT — bebas digunakan, dimodifikasi, dan didistribusikan.

---

## 💬 Penutup

Aplikasi ini adalah langkah awal yang sempurna untuk mempelajari Rust sambil membangun sesuatu yang **berguna dan nyata**.  
Semoga membantumu lebih nyaman dengan Rust — dan selamat menyelesaikan todo-mu! ✅