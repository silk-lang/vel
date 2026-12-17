// Overwrite through index: Vec, slices, arrays, nested.
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn set_slice(s: &mut [E], i: usize) { s[i] = E(100 + i as u8); println!("after s[{}]", i); }
fn main() {
    let mut v = vec![E(1), E(2), E(3)];
    v[1] = E(20);
    println!("after v[1]");
    set_slice(&mut v, 2);
    let mut a = [E(4), E(5)];
    a[0] = E(40);
    println!("after a[0]");
    let i = 1;
    a[i] = E(50);
    println!("after a[i]");
    set_slice(&mut a, 0);
    let mut vv = vec![vec![E(7)], vec![E(8)]];
    vv[1][0] = E(80);
    println!("after vv[1][0]");
    vv[0] = vec![E(70), E(71)];
    println!("after vv[0]");
    let mut t = (E(9), [E(10), E(11)]);
    t.1[1] = E(110);
    println!("after t.1[1]");
    let mut s = String::from("x");
    { let r = &mut s; *r = String::from("y"); }
    println!("{}", s);
    println!("end");
}
