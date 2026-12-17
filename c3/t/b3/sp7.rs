fn main() { let v = vec![1, 2]; let h = std::thread::spawn(|| v.len()); println!("{}", h.join().unwrap()); }
