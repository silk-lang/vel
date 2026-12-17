// Assignments whose right-hand side consumes the destination, raw-pointer writes in tiny functions,
// struct update syntax, and swapping through references.
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
#[derive(Default)]
struct S { a: Option<E>, b: Option<E>, n: u8 }
unsafe fn raw_store(p: *mut E) { *p = E(77); }
unsafe fn raw_write(p: *mut E) { std::ptr::write(p, E(78)); }
fn bump(e: E) -> E { E(e.0 + 1) }
fn main() {
    let mut s = String::from("a");
    s = s + "b";
    println!("{}", s);
    let mut v = vec![E(1), E(2)];
    v = v.into_iter().rev().collect();
    println!("rev {}", v[0].0);
    let mut e = E(3);
    e = { let t = e; bump(t) };
    println!("e={}", e.0);
    let mut x = E(10);
    unsafe { raw_store(&mut x); }
    println!("after raw_store {}", x.0);
    let mut y = std::mem::ManuallyDrop::new(E(11));
    unsafe { raw_write(&mut *y); }
    println!("after raw_write {}", y.0);
    unsafe { std::mem::ManuallyDrop::drop(&mut y); }
    let base = S { a: Some(E(20)), b: Some(E(21)), n: 1 };
    let mut t = S { a: Some(E(22)), ..base };
    println!("update n={}", t.n);
    t = S { n: 2, ..Default::default() };
    println!("t reset");
    let (mut p, mut q) = (E(30), E(31));
    {
        let (rp, rq) = (&mut p, &mut q);
        std::mem::swap(rp, rq);
        *rp = E(32);
    }
    println!("p={} q={}", p.0, q.0);
    let mut opt = Some(E(40));
    if let Some(inner) = opt.as_mut() { *inner = E(41); }
    opt = opt.map(bump);
    println!("opt {}", opt.as_ref().unwrap().0);
    println!("end");
}
