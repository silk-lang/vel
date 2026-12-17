fn id<T>(x: T) -> T { x }
fn main() {
    let x: i8 = id(-128);
    println!("{}", x);
    let y = -128i8;
    println!("{}", y);
    let z: i8 = -128;
    println!("{}", z);
}
