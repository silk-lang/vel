struct Sp<'a, P> { v: &'a [u8], p: P, fin: bool }
trait T { fn sp<P: FnMut(&u8) -> bool>(&self, p: P) -> Sp<'_, P>; fn sp2(&self) -> Sp<'_, ()>; }
impl T for [u8] { fn sp<P: FnMut(&u8) -> bool>(&self, p: P) -> Sp<'_, P> { Sp { v: self, p, fin: false } } fn sp2(&self) -> Sp<'_, ()> { Sp { v: self, p: (), fin: false } } }
fn main() {
    let e: [u8; 0] = [];
    let a = e.sp(|x| *x == 0); println!("{} {}", a.fin, a.v.len());
    let b = e.sp2(); println!("{} {}", b.fin, b.v.len());
    let mut a2 = e.sp(|x| *x == 0); println!("{}", (a2.p)(&0));
}
