fn id<T>(t: T) -> T { t }
fn pick<T, U>(t: T, _u: U) -> T { t }
fn main() {
    let mut x = 1u8; let mut y = 2u8;
    let a = pick(&x, &y); y = 5; println!("{} {}", a, y);
    let b = id(&y); println!("{}", b); x = 3; println!("{}", x);
    let s = String::from("s"); let t = id(s.as_str()); println!("{}", t);
}
