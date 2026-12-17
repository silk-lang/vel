#[derive(Debug, Default)] struct D { w: (bool, char), t: (u8, String, Vec<i32>), n: ((), (i64,)), z: Option<(u8, u8)> }
fn main() {
    println!("{:?}", D::default());
    let a: (i32, f64, &str) = Default::default();
    let b = <(u8, bool, char, i16, u16, i32, u32, i64, u64, i128, u128, isize)>::default();
    println!("{:?} {:?}", a, b);
    let (x, y): (String, Vec<u8>) = Default::default();
    println!("{:?} {:?}", x, y);
}
