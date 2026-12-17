fn main() { let a = Box::new(1u32) as Box<u64>; let b = Box::new(1u32) as Box<dyn Iterator<Item = u8>>; }
