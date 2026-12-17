// ZST types with Drop impls in many positions.
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop D {}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
struct Unit2;
impl Drop for Unit2 { fn drop(&mut self) { println!("drop Unit2"); } }
struct HasZ { _a: Z, n: u8 }
struct HasZ2 { _a: Unit2, _b: Z }
enum En { A(Z), B(u8), C }
fn take(z: Z) { println!("take z"); let _ = z; }
fn take_ignore(_: Z) { println!("take_ignore"); }
fn make() -> Z { Z }
fn main() {
    { let _d = Z; println!("in scope"); }
    let mut z = Z;
    z = Z;
    println!("after assign");
    drop(z);
    println!("after drop");
    let _ = Z;
    println!("after let _");
    make();
    println!("after expr stmt");
    let h = HasZ { _a: Z, n: 3 };
    println!("h {}", h.n);
    drop(h);
    println!("after drop h");
    let h2 = HasZ2 { _a: Unit2, _b: Z };
    drop(h2);
    println!("after h2");
    let t = (Z, D("t1"), Unit2);
    drop(t);
    println!("after tuple");
    let arr = [Z, Z, Z];
    drop(arr);
    println!("after array");
    let mut v = Vec::new();
    v.push(Z); v.push(Z);
    println!("vec len {}", v.len());
    v.pop();
    println!("after pop");
    drop(v);
    println!("after vec");
    let o = Some(Z);
    drop(o);
    let o2: Option<Z> = None;
    drop(o2);
    println!("after option");
    let e = En::A(Z);
    drop(e);
    let e2 = En::B(1);
    drop(e2);
    let e3 = En::C;
    drop(e3);
    println!("after enum");
    take(Z);
    take_ignore(Z);
    let b = Box::new(Z);
    drop(b);
    println!("after box");
    let mut zz = [Z, Z];
    zz[1] = Z;
    println!("after zz[1]");
    let r = &mut zz[0];
    *r = Z;
    println!("after *r");
    {
        let _a = D("a");
        let _z = Z;
        let _b = D("b");
        let _u = Unit2;
    }
    println!("end");
}
