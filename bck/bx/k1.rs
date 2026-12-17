struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let b = Box::new((D(1), D(2)));
    let x = b.1;
    println!("moved {}", x.0);
}
