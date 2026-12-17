struct N<'a>(&'a u8, String);
fn main() { let mut z = 1u8; let mut n = N(&z, String::new()); z = 3; n = N(&7, String::from("a")); println!("{} {}", z, n.1); }
