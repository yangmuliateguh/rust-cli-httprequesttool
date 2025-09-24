# 🦀 rust-cli-httprequesttool | Simple HTTP CLI Tool in Rust

Sebuah tool baris perintah (CLI) sederhana yang menyerupai `curl`, dibuat dengan **Rust** untuk mengirim permintaan HTTP GET dan menampilkan respons.

> 💡 Tujuan: Belajar dasar-dasar Rust untuk pengembangan backend — async, error handling, CLI parsing, dan HTTP client.

---

## 🚀 Fitur

- Kirim request HTTP GET ke URL apa pun
- Otomatis tambahkan `User-Agent` agar tidak diblokir
- Validasi URL (harus dimulai dengan `http://` atau `https://`)
- Tampilkan error HTTP dengan jelas (misal: 404, 503)

---

## 🛠️ Instalasi & Penggunaan

### Prasyarat
- [Rust](https://www.rust-lang.org/tools/install) (versi 1.70+)

### Jalankan Langsung
```bash
git clone <repo-url>  # jika sudah di-upload
cd mycurl
cargo run -- https://httpbin.org/get
```

### Contoh Output
```json
{
  "args": {},
  "headers": {
    "User-Agent": "mycurl/0.1 (Rust CLI tool)",
    "Host": "httpbin.org"
  },
  "origin": "119.182.61.238",
  "url": "https://httpbin.org/get"
}
```

### Contoh Error
```bash
$ cargo run -- example.com
Error: URL must start with http:// or https://
```

---

## 📦 Dependensi Utama

- [`reqwest`](https://crates.io/crates/reqwest) – HTTP client async
- [`tokio`](https://crates.io/crates/tokio) – Runtime async
- [`clap`](https://crates.io/crates/clap) – Parsing argumen CLI

---

## 🧪 Testing Alternatif

Coba dengan URL lain:
```bash
cargo run -- https://example.com
cargo run -- https://httpbin.org/ip
cargo run -- https://jsonplaceholder.typicode.com/posts/1
```

---

## 📝 Catatan

- Tool ini hanya mendukung **GET** untuk versi dasar.
- Dibuat untuk **pembelajaran**, bukan pengganti `curl` atau `httpie`.

---

## 📜 Lisensi

MIT — lihat file `LICENSE` (opsional, bisa ditambahkan nanti).