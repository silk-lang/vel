struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn main() {
    let mut zz = [Z, Z];
    zz[1] = Z;
    println!("after zz[1]");
    let i = std::hint::black_box(0);
    zz[i] = Z;
    println!("after zz[i]");
    let mut t = (Z, 1u8);
    t.0 = Z;
    println!("after t.0");
    let mut ea = [E(1), E(2)];
    ea[1] = E(3);
    println!("after ea[1]");
}
