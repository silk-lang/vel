fn make_counter() -> impl FnMut() -> u32 { let mut c = 0; move || { c += 1; c } }
fn main() { let mut f = make_counter(); f(); println!("{}", f()); }
