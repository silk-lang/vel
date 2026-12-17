macro_rules! show { ($l:literal) => { println!("{} {}", stringify!($l), $l) } }
const C: f32 = 3f32;
fn main() {
    println!("{} {} {}", 9f64.sqrt(), (-1f64).sqrt().is_nan(), 2f64.powi(10));
    let a = 1_000f32; let b = 0f64; let c: f64 = 12_5f64 / 4f64;
    println!("{} {} {} {}", a, b, c, C * 2f32);
    show!(7f64); show!(0x1f); show!(1e3f32);
    let t = (1, 2); println!("{}", t.0);
    println!("{:?}", [1f32, 2.5, 3f32]);
    match 4f64 { x if x > 3f64 => println!("big {}", x), _ => println!("small") }
}
