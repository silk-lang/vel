fn main() { let s = String::from("héllo"); let i = std::hint::black_box(2); println!("{}", &s[..i]); }
