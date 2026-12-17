fn f() -> impl FnMut() -> u32 { let mut c = 0; move || { c += 1; c as u64 } } fn main() { let mut g = f(); println!("{}", g()); }
