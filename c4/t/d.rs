struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let arr = [D("a1"), D("a2")];
    let [first, _] = arr;
    println!("first {}", first.0);
}
