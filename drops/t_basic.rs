struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn set(s: &mut E) { *s = E(9); println!("after set"); }
struct D;
impl Drop for D { fn drop(&mut self) { println!("drop D"); } }
fn main() {
    let mut e = E(1); set(&mut e); println!("end");
    { let _d = D; println!("in scope"); }
    let mut d = D;
    d = D;
    println!("after assign");
    drop(d);
    println!("after drop");
}
