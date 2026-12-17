struct W<T>(T);
impl<T: Clone> Clone for W<T> { fn clone(&self) -> Self { W(self.0.clone()) } }
impl<T> Copy for W<T> {}
fn main() {}
