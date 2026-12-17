struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn make(n: u8) -> D { println!("make {}", n); D(n) }
fn pair(n: u8) -> (D, D) { (make(n), make(n + 1)) }
fn main() {
    let mut a = make(1);
    let mut b = make(2);
    (a, b) = pair(3);
    println!("{} {}", a.0, b.0);
}
