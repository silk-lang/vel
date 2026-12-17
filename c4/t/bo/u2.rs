trait T<R = Self> { type O; fn t(self, r: R) -> Self::O; }
#[derive(Clone, Copy)]
struct W(i32);
impl T for i32 { type O = i32; fn t(self, r: i32) -> i32 { self + r } }
impl T<i32> for W { type O = W; fn t(self, r: i32) -> W { W(self.0 + r) } }
impl T<W> for i32 { type O = W; fn t(self, r: W) -> W { W(self + r.0) } }
impl T for W { type O = W; fn t(self, r: W) -> W { W(self.0 + r.0) } }
fn main() {
    let a = 5i32;
    println!("{}", a.t(8));
}
