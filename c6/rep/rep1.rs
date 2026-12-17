struct A<const N: usize>([u16; N]);
impl<const N: usize> A<N> { fn new(x: u16) -> Self { A([x; N]) } }
fn main() { let a = A::<3>::new(9); println!("{:?}", a.0); let b: [String; 2] = std::array::from_fn(|i| i.to_string()); println!("{:?}", b); }
