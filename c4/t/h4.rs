enum E { A(u8, u32, u16), B(u64), C }
fn f(e: &E) -> usize { match e { E::A(a, b, c) => *a as usize + *b as usize + *c as usize, E::B(x) => *x as usize, E::C => 1 } }
fn main() {
    let v = [E::A(1, 2, 3), E::B(10), E::C];
    let s: usize = v.iter().map(f).sum();
    let o: Option<(u8, u32)> = Some((3, 4));
    let t = match o { Some((a, b)) => a as usize + b as usize, None => 0 };
    let st = String::from("abc");
    std::process::exit((s + t + st.len() + std::mem::size_of::<E>()) as i32);
}
