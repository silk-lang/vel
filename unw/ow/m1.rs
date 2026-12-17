struct D(u8);
impl Drop for D { fn drop(&mut self) {} }
fn make() -> D { D(1) }
fn main() {
    let mut x = make();
    x = make();
    let _ = x.0;
}
