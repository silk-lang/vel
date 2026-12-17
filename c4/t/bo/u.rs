trait T<R> { type O; fn t(self, r: R) -> Self::O; }
struct W;
impl T<i32> for i32 { type O = i32; fn t(self, r: i32) -> i32 { self + r } }
impl T<W> for i32 { type O = W; fn t(self, _r: W) -> W { W } }
fn main() {
    let a = 5i32;
    println!("{}", a.t(8));
}
