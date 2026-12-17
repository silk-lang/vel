#[derive(Clone, Copy, Debug)] struct W<T>(T);
fn main() { let a = W(3); let b = a; println!("{:?} {:?}", a, b); }
