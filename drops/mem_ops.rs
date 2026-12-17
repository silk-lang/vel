// mem::replace / swap / take must not add drops.
use std::mem;
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
#[derive(Default)]
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
#[derive(Default)]
struct S { v: Vec<u8>, name: String }
impl Drop for S { fn drop(&mut self) { println!("drop S {} {:?}", self.name, self.v); } }
fn main() {
    let mut a = E(1);
    let old = mem::replace(&mut a, E(2));
    println!("replaced {}", old.0);
    let mut b = E(3);
    mem::swap(&mut a, &mut b);
    println!("swapped {} {}", a.0, b.0);
    let mut s = S { v: vec![1], name: "s".to_string() };
    let t = mem::take(&mut s);
    println!("took {}", t.name);
    let mut z = Z;
    let z2 = mem::replace(&mut z, Z);
    println!("z replaced");
    let z3 = mem::take(&mut z);
    println!("z taken");
    drop(z2); drop(z3);
    let mut o = Some(E(7));
    let t2 = o.take();
    println!("o taken {}", t2.is_some());
    o.replace(E(8));
    println!("o replaced");
    let r = o.insert(E(9));
    r.0 = 10;
    println!("end");
}
