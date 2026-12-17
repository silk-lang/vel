fn f<U: ?Sized>(u: &U) -> usize { std::mem::size_of_val(u) }
fn main() { let c = |x: &[u8]| x.len(); println!("{} {}", f("hello"), c(&[1, 2, 3])); }
