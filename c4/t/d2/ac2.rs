use std::fmt::{Debug, Display};
struct S(i32);
fn main() {
    let m: &mut [&dyn Debug] = &mut [&1, &'c']; m[0] = &"z"; println!("{:?}", m);
    let a: &[u8] = &[1, 255]; println!("{:?}", a);
    let n: &[[u8; 2]] = &[[1, 2], [3, 4]]; println!("{:?}", n);
    let e: &[i32] = &[]; println!("{:?}", e);
    let fs: &[Box<dyn Fn() -> i32>] = &[Box::new(|| 1), Box::new(|| 2)]; println!("{}", fs.iter().map(|f| f()).sum::<i32>());
    let d: &[&dyn Display] = &[&1u8, &"two", &3.5f32]; for x in d { print!("{} ", x); } println!();
    let s: &[&str] = &["a", "b"]; println!("{:?}", s);
    println!("{}", &[1u8, 2] == &[1, 2][..]);
    let p: &[Option<&dyn Debug>] = &[Some(&1), None, Some(&S(3).0)]; println!("{:?}", p);
    let nested: &[&[&dyn Debug]] = &[&[&1, &"x"], &[]]; println!("{:?}", nested);
    let r = &[1, 2]; let q: &[i64] = r; println!("{:?}", q);
}
