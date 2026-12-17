// Closures capturing by &mut / by move, assigning captured places.
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
struct S { a: E, b: Option<E> }
fn call<F: FnMut()>(mut f: F) { f(); f(); }
fn call_once<F: FnOnce() -> E>(f: F) -> E { f() }
fn main() {
    let mut o = Some(E(1));
    let mut cl = || { o = None; println!("o cleared"); };
    cl();
    println!("after cl");
    let mut x = E(2);
    let mut n = 3u8;
    call(|| { x = E(n); n += 1; });
    println!("after call x={}", x.0);
    let mut s = S { a: E(10), b: Some(E(11)) };
    call(|| { s.a = E(12); s.b = None; });
    println!("after s");
    let mut z = Z;
    call(|| { z = Z; });
    println!("after z");
    let e = E(20);
    let r = call_once(move || { let k = e; E(k.0 + 1) });
    println!("r={}", r.0);
    let mut v = vec![E(30), E(31)];
    let mut setter = |i: usize, val: E| v[i] = val;
    setter(0, E(32));
    setter(1, E(33));
    println!("after setter");
    let mut boxed: Box<dyn FnMut(u8)> = { let mut held = E(40); Box::new(move |k| { held = E(k); println!("held set"); }) };
    boxed(41);
    boxed(42);
    drop(boxed);
    println!("end");
}
