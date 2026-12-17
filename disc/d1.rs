use std::convert::Infallible;
#[allow(dead_code)]
enum E { A(Infallible), B(u32), C(u64), D }
#[allow(dead_code)]
enum F { X(Infallible), Y(u8, u8), Z(u16), W(Infallible), V }
fn name(e: &E) -> &'static str { match e { E::A(_) => "A", E::B(_) => "B", E::C(_) => "C", E::D => "D" } }
fn namef(e: &F) -> u32 { match e { F::X(_) => 0, F::Y(a, b) => *a as u32 + *b as u32, F::Z(z) => *z as u32, F::W(_) => 9, F::V => 7 } }
fn main() {
    let v = vec![E::B(3), E::C(4), E::D];
    for e in &v { print!("{} ", name(e)); }
    let w = vec![F::Y(1, 2), F::Z(30), F::V];
    for f in &w { print!("{} ", namef(f)); }
    println!("{:?}", v.iter().map(|e| std::mem::discriminant(e) == std::mem::discriminant(&E::D)).collect::<Vec<_>>());
}
