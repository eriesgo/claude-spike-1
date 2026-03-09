use std::env;

fn main() {
    let name = env::args().nth(1).unwrap_or_else(|| {
        eprintln!("Usage: hello <name>");
        std::process::exit(1);
    });
    println!("Hello {}", name);
}
