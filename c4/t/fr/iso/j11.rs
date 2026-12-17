fn main() { let b = std::env::args().count() > 0; let d = b & true; std::process::exit(d as i32); }
