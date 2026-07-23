# ⚡ Axiom Programming Language (v0.6)

Axiom adalah bahasa pemrograman modern, ringan, dan cepat berbasis Rust yang dilengkapi dengan Web Server Native & Live Hot-Reload.

## 🚀 Fitur Utama
- **Standard Math Engine:** Kalkulasi `Int` & `Float` presisi tinggi (Kabataku).
- **Built-in Hot-Reload:** Eksekusi otomatis setiap kali file `.ax` di-save (`Ctrl + S`).
- **Native Web Engine:** Bikin web server sederhana langsung dari skrip Axiom.

## 📦 Cara Install & Jalankan

```cmd
# 1. Build & Install CLI Axiom
cargo install --path .

# 2. Jalankan skrip Axiom dengan Hot-Reload aktif
axiom run test.ax
```

## Contoh Code

// 1. Deklarasi Variabel & Kalkulasi Matematika
Int x = 20
Int y = 5
Float hitung = (x * 3.14) / y

print("Hasil: " + hitung)

// 2. Callback untuk Tombol Web
fn Void handle_calc() {
    print("Tombol di Web dipencet!")
}

// 3. UI Web Native
web_title("⚡ Axiom Web Engine")
web_text("Hello World dari bahasa pemrograman Axiom!")
web_button("Hitung Data", handle_calc)

// 4. Jalankan Web Server di Port 8080
web_serve(8080)