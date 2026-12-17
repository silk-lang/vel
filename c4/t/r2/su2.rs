use std::fmt::Debug;
use std::rc::Rc;
struct S<T: ?Sized> { tag: u16, v: T }
struct O<T: ?Sized> { a: u8, inner: S<T> }
struct P<'a, X, T: ?Sized> { x: &'a X, t: T }
fn total(s: &S<[u32]>) -> u32 { s.v.iter().sum::<u32>() + s.tag as u32 }
fn show(s: &S<dyn Debug>) -> String { format!("{}:{:?}", s.tag, &s.v) }
fn main() {
    let a = S { tag: 1, v: [1u32, 2, 3] };
    println!("{}", total(&a));
    let d: &S<dyn Debug> = &S { tag: 2, v: "hi" };
    println!("{}", show(d));
    println!("{}", show(&S { tag: 3, v: vec![1, 2] }));
    let b: Box<S<[u8]>> = Box::new(S { tag: 4, v: [9u8; 5] });
    println!("{} {} {}", b.tag, b.v.len(), std::mem::size_of_val(&*b));
    let o: &O<[i8]> = &O { a: 5, inner: S { tag: 6, v: [-1i8, -2] } };
    println!("{} {} {:?}", o.a, o.inner.tag, &o.inner.v);
    let r: Rc<S<dyn Debug>> = Rc::new(S { tag: 7, v: 1.5f64 });
    println!("{}", show(&r));
    let x = 10u64;
    let p: &P<u64, [u16]> = &P { x: &x, t: [1u16, 2, 3, 4] };
    println!("{} {}", p.x, p.t.len());
    let m: &mut S<[u32]> = &mut S { tag: 8, v: [0u32; 4] };
    m.v[2] = 5;
    println!("{:?} {}", &m.v, std::mem::size_of::<&S<[u32]>>());
    let many: Vec<Box<S<dyn Debug>>> = vec![Box::new(S { tag: 1, v: 'c' }), Box::new(S { tag: 2, v: (1, 2) })];
    for e in &many { println!("{}", show(e)); }
}
