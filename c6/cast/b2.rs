use std::fmt::Debug;
fn main() { let r = &7u8 as &dyn Debug; println!("{:?}", r); }
