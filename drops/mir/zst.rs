struct D;
impl Drop for D { fn drop(&mut self) { println!("drop D"); } }
fn main() {
    { let _d = D; println!("in scope"); }
}
