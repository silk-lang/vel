struct W<T>(T, u8);
impl<T: Clone> Clone for W<T> { fn clone(&self) -> Self { W(self.0.clone(), self.1) } }
impl<T> Copy for W<T> where T: Copy {}
fn main() { let w = W('x', 2); let v = w; println!("{} {} {}", w.0, v.1, v.0); }
