struct S(u8);
impl Drop for S { fn drop(&mut self) { println!("drop {}", self.0); } }
struct T;
impl T { fn drop(&self) -> u8 { 9 } }
const fn g() -> i32 { 4 }
const C: i32 = g() + 1;
fn main() {
    let s = S(1);
    drop(s);
    let t = T;
    println!("{} {}", t.drop(), C);
    let v = vec![S(2)];
    std::mem::drop(v);
}
