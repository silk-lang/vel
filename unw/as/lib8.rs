use std::pin::Pin;
struct R<T>(Option<T>);
impl<T> R<T> {
    fn get(mut self: Pin<&mut Self>) -> Option<T> where T: Unpin { self.0.take() }
}
struct S<T>(Option<T>);
impl<T: Unpin> S<T> {
    fn get(mut self: Pin<&mut Self>) -> Option<T> { let s: &mut S<T> = &mut *self; s.0.take() }
}
fn main() {
    let mut r = R(Some(5));
    println!("{:?}", Pin::new(&mut r).get());
    let mut s = S(Some(6));
    println!("{:?}", Pin::new(&mut s).get());
}
