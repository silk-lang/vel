fn cap<T>(t: T) -> impl Fn() + Copy { move || { let _ = &t; } }
fn main() { cap(String::new())(); }
