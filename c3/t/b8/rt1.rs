use std::mem::{self, MaybeUninit};
use std::ptr;
#[derive(Debug, Clone, PartialEq)]
struct Big { a: [u64; 9], s: String, z: () }
#[derive(Debug, Clone, Copy)]
struct Z;
fn rd<T: Clone>(v: &T) -> T { unsafe { ptr::read(v) } }
const fn cr() -> (u32, u8, i16) {
    let mut a = 3u32; let old = mem::replace(&mut a, 9);
    let mut m = MaybeUninit::<u8>::uninit(); let r = m.write(5); *r += 1;
    let x = [7i16, -8]; let y = unsafe { ptr::read(&x[1] as *const i16) };
    (old + a, unsafe { m.assume_init() }, y)
}
const CR: (u32, u8, i16) = cr();
fn main() {
    let b = Big { a: [3; 9], s: String::from("hey"), z: () };
    let c = rd(&b); mem::forget(c);
    let mut s = String::from("a"); let t = mem::replace(&mut s, String::from("bb")); println!("{} {}", s, t);
    let mut v = vec![1, 2, 3]; let w = mem::replace(&mut v, Vec::new()); println!("{:?} {:?}", v, w);
    let mut m = MaybeUninit::<Big>::uninit(); let r = m.write(b.clone()); r.a[0] = 1; let bb = unsafe { m.assume_init() }; println!("{:?}", bb);
    let z = Z; let z2 = unsafe { ptr::read(&z) }; println!("{:?}", z2);
    let f = 1.5f32; println!("{}", unsafe { ptr::read(&f) });
    let p = &v as *const Vec<i32>; let q = unsafe { p.read() }; println!("{:?}", q); mem::forget(q);
    let arr = [1u8, 2, 3, 4, 5]; let u: u8 = unsafe { ptr::read(arr.as_ptr().add(3)) }; println!("{}", u);
    let t2 = (1u8, 2u64, 3u16); println!("{:?}", unsafe { ptr::read(&t2) });
    let o: Option<Box<i32>> = Some(Box::new(4)); let o2 = unsafe { ptr::read(&o) }; mem::forget(o); println!("{:?}", o2);
    println!("{:?} {}", CR, b.s);
}
