enum E { V { a: u8 }, W(u8), U }
type A = E;
fn main() { let w: E = A::W(3); let u: E = A::U; match w { E::W(z) => println!("{z}"), _ => {} } match u { A::U => println!("u"), _ => {} } let f = A::W; if let E::W(q) = f(4) { println!("{q}"); } }
