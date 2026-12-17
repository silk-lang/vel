fn id(b: Box<dyn Fn() + '_>) -> Box<dyn Fn() + '_> { b }
fn main() { let mut z = 4u8; let b = id(Box::new(|| println!("{}", z))); z = 5; b(); println!("{}", z); }
