#[derive(Clone, Copy, Debug)] struct W<T: Iterator>(Option<T::Item>, u8);
fn main() { let w: W<std::ops::Range<i32>> = W(Some(3), 1); let v = w; println!("{:?} {:?}", w, v); }
