fn main() { let n = 3; let r: &i32 = &n; let s: &'_ i32 = &n; println!("{} {}", r, s); }
