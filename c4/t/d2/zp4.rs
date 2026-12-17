use std::fmt::Debug;
#[derive(Debug)] struct Z;
trait Tr { fn hi(&self) -> &'static str { "hi" } }
impl Tr for Z {}
impl Tr for [u64; 0] {}
fn main() {
    let e: [u64; 0] = [];
    let p = e.as_ptr(); println!("{} {}", p.is_null(), p as usize % 8 == 0);
    println!("{:?}", e.split(|x| *x == 0).count());
    println!("{:?}", e.iter().rev().next());
    let z = Z;
    let d: &dyn Tr = &z; println!("{} {}", d.hi(), (d as *const dyn Tr as *const u8).is_null());
    let od: Option<&dyn Debug> = Some(&z); println!("{:?}", od);
    let t: &dyn Tr = &e; println!("{}", t.hi());
    let units = [(); 0]; println!("{:?} {}", units.first(), units.as_ptr().is_null());
    let s: Option<&[u64]> = e.get(0..0); println!("{:?}", s);
    let mut m: [i32; 0] = []; println!("{:?}", m.iter_mut().next()); println!("{}", m.as_mut_ptr().is_null());
    println!("{:?}", e.chunks(2).next());
    println!("{:?}", e.windows(1).next());
    println!("{:?} {:?}", e.first(), e.split_first());
    let v: Vec<&[u64]> = vec![&e, &e[..]]; println!("{:?}", v);
    println!("{}", e.is_empty());
}
