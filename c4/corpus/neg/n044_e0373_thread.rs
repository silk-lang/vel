fn main() { let v = vec![1]; let h = std::thread::spawn(|| println!("{:?}", v)); h.join().unwrap(); }
