fn main() { let v = vec![1u8, 2]; let b: Box<dyn Iterator<Item = u8>> = Box::new(v.into_iter()); println!("{}", b.count()); }
