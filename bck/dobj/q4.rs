fn f(x: &u8) -> &dyn std::fmt::Debug { x }
fn main() { let mut z = 4u8; let d = f(&z); z = 5; println!("{:?}", d); }
