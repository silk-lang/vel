fn main() { let a = String::from("a"); let s = String::from("x"); let r = a + &s; println!("{}", r); let mut t = String::new(); t += &s; println!("{}", t); }
