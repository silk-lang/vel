use std::any::Any;
use std::hint::black_box;
fn main() {
    let v = [1, 2, 3, 4, 5, 6, 7];
    for c in v.rchunks(3) { println!("{:?}", c); }
    let mut m = [1, 2, 3, 4, 5];
    for c in m.rchunks_mut(2) { c[0] *= 10; }
    println!("{:?}", m);
    println!("{:?}", v.rchunks(3).rev().collect::<Vec<_>>());
    println!("{} {}", v.rchunks(3).len(), v.rchunks(2).nth(1).unwrap()[0]);
    println!("{}", v.rchunks_exact(3).remainder().len());
    println!("{} {} {}", 17u32.isqrt(), 1_000_000u64.isqrt(), 0usize.isqrt());
    println!("{} {}", 99i32.isqrt(), (i64::MAX).isqrt());
    println!("{} {}", 7u32.div_euclid(2), 7u32.rem_euclid(2));
    println!("{} {}", (-7i32).div_euclid(2), (-7i32).rem_euclid(2));
    println!("{}", 255u8.div_euclid(16));
    let x = black_box(3u64);
    println!("{} {}", x.pow(4), black_box(2i32).pow(10));
    println!("{}", black_box(2.0f64).powi(3));
    let b: Box<dyn Any + Send> = Box::new(5i32);
    println!("{:?}", b.downcast_ref::<i32>());
    let b2: Box<i32> = Box::new(7);
    let b3: Box<dyn Any + Send> = b2;
    println!("{:?}", b3.downcast::<i32>().ok());
    let r = std::panic::catch_unwind(|| { panic!("x") });
    println!("{}", r.is_err());
}
