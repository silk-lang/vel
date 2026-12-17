#[derive(Debug)] struct S(String);
const E: Option<S> = None;
fn main() { let a: [Option<S>; 3] = [E; 3]; println!("{:?}", a); }
