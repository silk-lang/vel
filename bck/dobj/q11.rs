fn f<'a, 'b>(x: &'a i32) -> &'b i32 { x }
fn main() { let z = 4; println!("{}", f(&z)); }
