use std::fmt::Debug;
fn a1(x: u32) -> u32 { x * 2 }
fn b1(x: u32) -> u32 { x * 3 }
fn main() {
    let r: &dyn Debug = &(1, 2);
    let s: &[u8] = &[1, 2, 3];
    let t: &[Box<dyn Debug>] = &[Box::new(1), Box::new("a")];
    let u: &[fn(u32) -> u32; 2] = &[a1; 2];
    let v: &(u8, &dyn Debug) = &(1, &5u16);
    let w: &[&dyn Debug] = &[&1u8, &"x"];
    let x: &[Option<fn(u32) -> u32>] = &[Some(a1), None, Some(b1)];
    println!("{:?} {:?} {:?} {} {:?} {:?} {}", r, s, t, u[1](1), v, w, x.len());
}
