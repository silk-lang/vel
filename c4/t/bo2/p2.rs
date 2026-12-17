use std::ops::*;
fn f<T: Add<Output = i32>>(a: T, b: T) -> i32 { a + b }
fn g<T: Add<U, Output = i32>, U>(a: T, b: U) -> i32 { a + b }
fn h<T: Neg<Output = f64>>(a: T) -> f64 { -a }
fn k<T: AddAssign<U>, U>(a: &mut T, b: U) { *a += b; }
fn main() {
    let a = 5i32;
    let r = &a;
    println!("{}", r.bitor(8));
    println!("{}", (&a).add(1));
    println!("{}", a.bitor(&8));
    let x = 3;
    println!("{}", f(&x, &x));
    println!("{}", g(x, &x));
    println!("{}", g(&x, x));
    println!("{}", h(&2.5));
    let mut m = 1u8;
    k(&mut m, &4u8);
    println!("{}", m);
    let v = vec![1, 2, 3];
    println!("{}", v.iter().fold(0, |acc, x| acc + x));
    println!("{}", v.iter().fold(0, |acc, x| acc.add(x)));
    println!("{}", v.iter().map(|x| x - 1).sum::<i32>());
    println!("{}", v.iter().copied().reduce(|a, b| a * b).unwrap());
    let fl = [1.5f32, 2.0];
    println!("{}", fl.iter().fold(0.0, |a, b| a + b));
    println!("{}", &fl[0] * &fl[1]);
    println!("{} {}", -&a, !&a);
    let mut z = 10i64;
    z -= &3;
    z *= &2;
    println!("{}", z);
    let y = &&7;
    println!("{}", **y + 1);
    println!("{}", &1 + &2);
    let w = &1;
    let w2 = w + 1;
    let q: u16 = w2;
    println!("{}", q);
}
