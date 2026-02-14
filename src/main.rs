#![allow(dead_code)]
fn main() {
    println!("Hello, world!");
}

#[test]
fn test_simple() {
    println!("Hello Ibrohim")
}

// ! Chapter 1 : Assertion
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[test]
fn test_add() {
    let result = add(2, 3);
    assert_eq!(result, 5, "2 + 3 hasilnya harus 5")
}

// ! Chapter 2 : Panic
fn start_application(host: &str, port: u16) {
    if host == "localhost" {
        panic!("You can't use localhost as host")
    } else {
        println!("Starting application on {}:{}", host, port)
    }
}

#[test]
#[should_panic] // unit test harus panic kalau tidak error
fn test_start_aplication() {
    start_application("localhost", 8080);
}

// ! Chapter 3 : Ignore
#[test]
#[ignore = "masih berfikir"]
fn test_ignored() {
    println!("This test is ignored")
}

// cara mengeksekusi ignored : cargo test -- --ignored

// ! Chapter 4 : Tes Result
#[test]
fn test_add_again() -> Result<(), String> {
    let result = add(2, 3);
    if result == 5 {
        Ok(())
    } else {
        Err("2 + 3 Hasilnya harus 5".to_string())
    }
}

pub fn kali() -> i8 {
    5
}

// ! Chapter 5 : Integration  Tes
// integration tes hanya boleh pada library saja,

// ! Chapter 6 : Test Module
// test yang di masukkan ke dalam sub module

#[cfg(test)]
mod tests {
    use hello::say_hello;

    #[test]
    fn test_percobaan() {
        let a = say_hello();
        assert_eq!(a, "Hello Ibrohim".to_string());
    }
}
