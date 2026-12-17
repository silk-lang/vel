struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
const fn wrap<T>(x: T) -> Option<T> { Some(x) }
const fn pass<T>(x: T) -> T { let y = x; y }
const fn pair<T, U>(a: T, b: U) -> (U, T) { (b, a) }
const fn keep<T: Copy>(x: T, _y: T) -> T { x }
struct W<T> { v: T, n: u32 }
impl<T> W<T> {
    const fn new(v: T) -> Self { W { v, n: 1 } }
    const fn get(&self) -> &T { &self.v }
}
const unsafe fn put<T: Copy>(p: *mut T, v: T) { *p = v }
const fn sel<T: Copy>(c: bool, a: T, b: T) -> T { if c { a } else { b } }
const C1: Option<u32> = wrap(3);
const C2: (u8, i64) = pair(-4i64, 9u8);
const C3: u32 = { let mut x = 1u32; unsafe { put(&mut x, 7) }; x };
fn main() {
    let a = wrap(D("a"));
    let b = pass(String::from("bee"));
    let (d, c) = pair(D("c"), vec![1, 2, 3]);
    let w = W::new(D("w"));
    let inner = w.get().0;
    println!("{} {} {:?} {} {} {:?} {:?} {}", b, keep(5, 6), d, sel(true, 1, 2), C3, C1, C2, w_n());
    drop(c);
    drop(a);
    drop(inner);
    println!("end");
}
fn w_n() -> u32 { W::new(1u8).n }
