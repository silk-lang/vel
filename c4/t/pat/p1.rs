enum E { A(i32, i32), V { x: u8, y: u8 } }
struct T(i32, u8, char);
struct S { a: i32, b: u8 }
fn main() {
    let E::A(p, q) = E::A(1, 2) else { return };
    let T(a, .., c) = T(1, 2, 'c');
    let T(.., z) = T(3, 4, 'z');
    let S { a: aa, .. } = S { a: 7, b: 8 };
    let S { b, a: _ } = S { a: 7, b: 9 };
    if let E::V { y, .. } = (E::V { x: 1, y: 5 }) { println!("{}", y); }
    let T { 1: w, .. } = T(0, 6, 'w');
    println!("{} {} {} {} {} {} {} {}", p, q, a, c, z, aa, b, w);
}
