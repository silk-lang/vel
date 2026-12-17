fn id(b: Box<dyn Fn()>) -> Box<dyn Fn()> { b }
fn main() { let mut z = 4u8; let b = id(Box::new(|| println!("{}", z))); z = 5; b(); println!("{}", z); }
