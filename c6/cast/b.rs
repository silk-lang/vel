use std::fmt::Debug;
fn main() { let b = Box::new(5) as Box<dyn Debug>; let r = &7u8 as &dyn Debug; let a = [1, 2, 3]; let sl = &a as &[i32]; println!("{:?} {:?} {:?}", b, r, sl); }
