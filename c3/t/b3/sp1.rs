fn main() { let s = String::from("a"); let h = std::thread::spawn(|| println!("{}", s)); h.join().unwrap(); }
