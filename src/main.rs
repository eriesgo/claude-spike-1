use std::env;

fn greet(name: &str) -> String {
    format!("Hello {}", name)
}

fn main() {
    let name = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: hello <name>");
        std::process::exit(1);
    });
    println!("{}", greet(&name));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_greet() {
        assert_eq!(greet("Alice"), "Hello Alice");
    }

    #[test]
    fn test_greet_different_name() {
        assert_eq!(greet("Bob"), "Hello Bob");
    }

    #[test]
    fn test_greet_empty_string() {
        assert_eq!(greet(""), "Hello ");
    }

    #[test]
    fn test_greet_whitespace_only() {
        assert_eq!(greet("   "), "Hello    ");
    }

    #[test]
    fn test_greet_name_with_spaces() {
        assert_eq!(greet("John Doe"), "Hello John Doe");
    }

    #[test]
    fn test_greet_numeric_name() {
        assert_eq!(greet("123"), "Hello 123");
    }

    #[test]
    fn test_greet_special_characters() {
        assert_eq!(greet("O'Brien"), "Hello O'Brien");
    }

    #[test]
    fn test_greet_unicode() {
        assert_eq!(greet("José"), "Hello José");
    }

    #[test]
    fn test_greet_very_long_name() {
        let name = "A".repeat(1000);
        assert_eq!(greet(&name), format!("Hello {}", name));
    }
}
