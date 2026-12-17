enum E { A, B(i32) }
fn main() {
    let c;
    E::B(c) = E::B(5);
    println!("{}", c);
}
