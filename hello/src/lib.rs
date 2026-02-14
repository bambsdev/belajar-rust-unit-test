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
