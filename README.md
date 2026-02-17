# 📚 Rust Unit Testing - Ringkasan Pembelajaran

## 📋 Daftar Isi

1. [Pengenalan Unit Testing](#-pengenalan-unit-testing)
2. [Assertion](#-assertion--assert_eq)
3. [Panic](#-panic--should_panic)
4. [Ignore Test](#-ignore-test--ignore)
5. [Test Result](#-test-result--resultstringstring)
6. [Integration Test](#-integration-test)
7. [Test Module](#-test-module--cfgtest)
8. [Menjalankan Test](#-menjalankan-test)

---

## 🎯 Pengenalan Unit Testing

Unit testing adalah proses pengujian untuk memastikan bahwa setiap unit (fungsi, method, atau modul) kecil dari kode bekerja dengan benar sesuai yang diharapkan. Dalam Rust, framework testing sudah built-in tanpa perlu menambahkan dependency eksternal.

**Struktur Project:**

- Unit test ditempatkan dalam modul `#[cfg(test)]` di dalam file yang sama dengan source code
- Integration test ditempatkan dalam folder `tests/` di root project
- Library test ditempatkan dalam subfolder `tests/` dalam setiap package

---

## ✅ Assertion - `assert_eq!`

Assertion adalah pernyataan yang memastikan kondisi tertentu bernilai benar. Jika kondisi salah, test akan gagal.

### Fungsi:

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### Test dengan Assertion:

```rust
#[test]
fn test_add() {
    let result = add(2, 3);
    assert_eq!(result, 5, "2 + 3 hasilnya harus 5")
}
```

**Penjelasan:**

- `#[test]` - Macro yang menandai fungsi sebagai unit test
- `assert_eq!(actual, expected, message)` - Memastikan nilai actual sama dengan expected
- Pesan ketiga adalah pesan error yang ditampilkan jika assertion gagal
- Test dianggap sukses jika tidak ada panic

**Menjalankan test:**

```bash
cargo test test_add
```

---

## 🔥 Panic - `#[should_panic]`

Panic adalah mekanisme error handling dalam Rust yang menghentikan eksekusi program. Untuk test yang mengharapkan panic, gunakan attribute `#[should_panic]`.

### Fungsi yang Panic:

```rust
fn start_application(host: &str, port: u16) {
    if host == "localhost" {
        panic!("You can't use localhost as host")
    } else {
        println!("Starting application on {}:{}", host, port)
    }
}
```

### Test dengan Should Panic:

```rust
#[test]
#[should_panic]
fn test_start_aplication() {
    start_application("localhost", 8080);
}
```

**Penjelasan:**

- `#[should_panic]` - Attribute yang menandai test harus panic untuk dianggap sukses
- Jika fungsi tidak panic, test dianggap gagal
- Jika fungsi panic, test dianggap sukses
- Ini berguna untuk testing error handling

---

## ⏭️ Ignore Test - `#[ignore]`

Ignore digunakan untuk melewati test tertentu saat menjalankan semua test. Berguna ketika test masih dalam pengembangan atau memerlukan setup khusus.

### Test yang Diabaikan:

```rust
#[test]
#[ignore = "masih berfikir"]
fn test_ignored() {
    println!("This test is ignored")
}
```

**Penjelasan:**

- `#[ignore]` - Attribute yang melewati test saat eksekusi normal
- String setelah `=` adalah reason/alasan mengapa test diabaikan
- Test yang diabaikan tidak akan dijalankan secara default

**Menjalankan test yang diabaikan:**

```bash
cargo test -- --ignored
```

**Menjalankan semua test termasuk yang diabaikan:**

```bash
cargo test -- --include-ignored
```

---

## 📊 Test Result - `Result<(), String>`

Selain assertion, test juga bisa menggunakan `Result` type untuk handling error. Ini memberikan cara yang lebih eksplisit untuk test.

### Test dengan Result Return Type:

```rust
#[test]
fn test_add_again() -> Result<(), String> {
    let result = add(2, 3);
    if result == 5 {
        Ok(())
    } else {
        Err("2 + 3 Hasilnya harus 5".to_string())
    }
}
```

**Penjelasan:**

- Return type `Result<(), String>` dibaca sebagai "Result yang berhasil dengan unit value, atau error dengan String"
- `Ok(())` - Menandakan test sukses tanpa nilai yang dikembalikan
- `Err(message)` - Menandakan test gagal dengan pesan error
- Lebih fleksibel dibanding assertion ketika logic test kompleks

**Keuntungan Result:**

- Lebih readable untuk logic yang kompleks
- Bisa menggunakan `?` operator untuk error propagation
- Lebih memisahkan test logic dari assertion

---

## 🔗 Integration Test

Integration test adalah test yang menguji interaksi antar modul atau package. Integration test hanya tersedia untuk library crate, bukan binary crate.

### File Lokasi:

```
tests/
├── hanya.rs
└── say_hello.rs
```

### Integration Test - hanya.rs:

```rust
use belajar_rust_unit_test::hanya_contoh;

#[test]
fn hanya_test() {
    let a = hanya_contoh();
    assert_eq!(a, 4)
}
```

### Integration Test - say_hello.rs (dari subpackage):

```rust
#[test]
fn test_say_hello() {
    let result = hello::say_hello();
    assert_eq!(result, "Hello Ibrohim");
}
```

**Penjelasan:**

- Integration test menggunakan public API dari library
- Setiap file dalam folder `tests/` dikompilasi sebagai crate yang terpisah
- Tidak bisa test private function melalui integration test
- Berada di luar source code, menguji behavior dari luar perspektif user

**Menjalankan integration test:**

```bash
cargo test --test hanya
```

---

## 🏗️ Test Module - `#[cfg(test)]`

Test module adalah cara mengorganisir unit test dalam modul terpisah di dalam source file yang sama. Ini menjaga kode test tetap dekat dengan implementasi.

### Test Module dalam main.rs:

```rust
#[cfg(test)]
mod tests {
    use hello::say_hello;

    #[test]
    fn test_percobaan() {
        let a = say_hello();
        assert_eq!(a, "Hello Ibrohim".to_string());
    }
}
```

### Test Module dalam lib.rs (hello/src/lib.rs):

```rust
pub fn say_hello() -> String {
    "Hello Ibrohim".to_string()
}

#[cfg(test)]
mod tests {
    use crate::say_hello;

    #[test]
    fn test_say_hello() {
        let result = say_hello();
        assert_eq!(result, "Hello Ibrohim".to_string())
    }
}
```

**Penjelasan:**

- `#[cfg(test)]` - Configuration attribute yang hanya mengkompilasi modul saat `cargo test` dijalankan
- Modul test bisa mengakses private function dari module parent
- `use crate::say_hello` - Mengimpor fungsi yang akan ditest
- Kode test tidak disertakan dalam binary release
- Menjaga kode test tetap dekat dengan implementasi untuk kemudahan maintenance

**Keuntungan:**

- Test closer to implementation
- Bisa test private function
- Lebih mudah untuk refactoring
- Code organization yang lebih baik

---

## 🚀 Menjalankan Test

### Perintah Dasar:

**Menjalankan semua test:**

```bash
cargo test
```

**Menjalankan test tertentu:**

```bash
cargo test test_add
cargo test test_add --lib
```

**Menjalankan test spesifik dan menampilkan println!:**

```bash
cargo test test_simple -- --nocapture
```

**Menjalankan test dengan multiple threads (default: number of CPU cores):**

```bash
cargo test -- --test-threads=1
```

**Menjalankan hanya test yang diabaikan:**

```bash
cargo test -- --ignored
```

**Menjalankan semua test termasuk ignored:**

```bash
cargo test -- --include-ignored
```

**Menjalankan hanya unit test (tidak integration test):**

```bash
cargo test --lib
```

**Menjalankan hanya integration test:**

```bash
cargo test --test '*'
```

**Menjalankan test dari package tertentu (dalam workspace):**

```bash
cargo test -p hello
```

---

## 📌 Ringkasan Topik Pembelajaran

| Topik                | Fitur                | Use Case                                         |
| -------------------- | -------------------- | ------------------------------------------------ |
| **Assertion**        | `assert_eq!`         | Test hasil yang pasti (ada 1 hasil benar)        |
| **Panic**            | `#[should_panic]`    | Test error handling dan panic scenarios          |
| **Ignore**           | `#[ignore]`          | Skip test yang masih WIP atau butuh setup khusus |
| **Result**           | `Result<(), String>` | Test dengan error handling yang lebih fleksibel  |
| **Integration Test** | `tests/` folder      | Test public API dan interaksi antar module       |
| **Test Module**      | `#[cfg(test)]`       | Organize unit test di dalam source file          |

---

**Dibuat untuk mempermudah referensi pembelajaran Rust Unit Testing** 🎉
