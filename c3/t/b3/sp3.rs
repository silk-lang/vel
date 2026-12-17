fn main() { let s = String::from("a"); let h = std::thread::spawn(move || println!("{}", s)); h.join().unwrap(); }
