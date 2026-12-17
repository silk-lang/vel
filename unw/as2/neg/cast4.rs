use std::rc::Rc;
fn main() { let a = Rc::new(1u8) as Box<u8>; let v = vec![1u8] as Vec<u16>; }
