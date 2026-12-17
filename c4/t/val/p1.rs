struct U;
struct T(u8);
enum E { A, B(u8) }
mod m { pub const K: u8 = 4; pub fn f() -> u8 { 5 } }
fn main() {
    let _u = U;
    let t = T(1);
    let a = E::A;
    let b = E::B(2);
    let c = T;
    let d = c(3);
    let v: Vec<u8> = Vec::new();
    let w = Option::Some(1).unwrap();
    let x = i32::MAX;
    let y = u8::from(3u8);
    if let E::A = a {}
    if let E::B(z) = b { println!("{} {} {} {} {} {} {} {}", t.0, z, d.0, v.len(), w, x, y, m::K + m::f()); }
    let n = String::new; println!("{:?}", n());
}
