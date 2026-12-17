// ZST drops through generics, trait objects, closures, args.
struct Z(());
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
struct G<T>(T);
impl<T> Drop for G<T> { fn drop(&mut self) { println!("drop G"); } }
trait T { fn hi(&self); }
impl T for Z { fn hi(&self) { println!("hi Z"); } }
fn generic<X>(x: X) { println!("generic"); drop(x); println!("generic end"); }
fn generic_keep<X>(_x: X) { println!("generic_keep"); }
fn by_arg(_z: Z) { println!("by_arg"); }
fn main() {
    generic(Z(()));
    generic_keep(Z(()));
    by_arg(Z(()));
    let g = G(Z(()));
    drop(g);
    println!("after G");
    let g2 = G(());
    drop(g2);
    println!("after G2");
    let b: Box<dyn T> = Box::new(Z(()));
    b.hi();
    drop(b);
    println!("after dyn");
    let z = Z(());
    let c = move || { z.hi(); };
    c();
    drop(c);
    println!("after closure");
    let z2 = Z(());
    let c2 = move || drop(z2);
    c2();
    println!("after closure2");
    let v: Vec<G<()>> = (0..3).map(|_| G(())).collect();
    println!("vec {}", v.len());
    let mut it = v.into_iter();
    it.next();
    println!("after next");
    drop(it);
    println!("end");
}
