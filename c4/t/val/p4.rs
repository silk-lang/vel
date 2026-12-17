#[derive(Debug)]
enum E { V { a: u8 }, W {}, U }
type A = E;
impl E {
    fn mk() -> Self { Self::V { a: 3 } }
    fn get(&self) -> u8 { match self { Self::V { a } => *a, Self::W {} => 1, Self::U => 0 } }
}
fn main() {
    let x = E::V { a: 9 };
    let y = E::W {};
    let z = A::U;
    let A::V { a } = E::mk() else { panic!() };
    println!("{:?} {:?} {:?} {} {} {}", x, y, z, a, x.get(), y.get());
    if let E::W { .. } = y { println!("w"); }
}
