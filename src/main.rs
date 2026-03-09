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
}
