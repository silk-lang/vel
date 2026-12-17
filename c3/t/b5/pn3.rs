fn f() -> &'static mut f64 { &mut (1.5f32 as f64) }
fn main() { println!("{}", f()); }
