fn id<T>(x: T) -> T { x }
fn main() {
    let y = -128i8; println!("{}", y);
    let z: i8 = -128; println!("{}", z);
    let x: i8 = id(-128); println!("{}", x);
    let w: i64 = id(-9223372036854775808); println!("{}", w);
    let v = id(-2147483648); println!("{}", v);
    let u = -(170141183460469231731687303715884105728i128); println!("{}", u);
    let t = -(5); println!("{}", t + 1);
    let f = -2.5f32; println!("{}", f);
    let m = std::hint::black_box(i8::MIN);
    println!("{}", std::panic::catch_unwind(|| -m).is_err());
    let n = std::hint::black_box(i8::MIN + 1); println!("{}", -n);
    let a = [-1i16, -32768, 32767]; println!("{:?}", a);
    match id(-3i32) { -3 => println!("neg3"), _ => println!("other") }
}
