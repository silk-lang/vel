fn f(x: f32) -> &'static f64 { &(x as f64) }
fn main() { println!("{}", f(1.0)); }
