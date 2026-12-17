trait T { fn f(&self) -> u8; } impl T for u8 { fn f(&self) -> u8 { *self } }
fn main() { let x = 3u8; let a = [4u8, 5]; let p = &x as *const u8; let q = &a as *const u8; let r = &a as *const [u8]; let d = &x as *const dyn T; let m = &mut 7u8 as *const u8; let s = &a[..] as *const [u8] as *const u8; unsafe { println!("{} {} {} {} {} {}", *p, *q, (&*r).len(), (*d).f(), *m, *s); } }
