fn main() { let r: &'static i32; { let t = 4; r = &t; } println!("{}", r); }
