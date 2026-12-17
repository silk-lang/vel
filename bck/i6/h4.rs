#[inline(never)] fn f() -> &'static f64 { &(1.5f32 as f64) }
fn main() { println!("{}", f()); }
