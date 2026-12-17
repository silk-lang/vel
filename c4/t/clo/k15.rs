fn main() { let f = || 5; let g = &f; println!("{} {}", f(), g()); }
