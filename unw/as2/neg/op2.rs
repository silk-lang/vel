fn f<'a>(v: &'a u8) -> Box<dyn Fn() -> u8 + 'static> { Box::new(move || *v) }
fn main() { let x = 1; let _ = f(&x); }
