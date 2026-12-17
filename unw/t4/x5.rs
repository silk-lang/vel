// negative: the temporary dies at the end of the let (E0716 in rustc)
struct D(u8);
impl Drop for D { fn drop(&mut self) {} }
fn id(d: &D) -> &D { d }
fn main() {
    let (a, _) = (id(&D(1)), 2);
    println!("{}", a.0);
}
