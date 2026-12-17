union U { a: u32, b: f32 }
fn f(r: &mut U) { r.a = 7; }
fn main() { let mut u = U { b: 1.0 }; f(&mut u); println!("{}", unsafe { u.a }); }
