fn main() { let s = String::from("a"); let r = &s; let h = std::thread::spawn(move || println!("{}", r)); h.join().unwrap(); }
