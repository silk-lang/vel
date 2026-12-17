struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let c = { let d = D(1); move || d.0 };
    println!("made");
    println!("{}", c());
    drop(c);
    println!("end");
}
