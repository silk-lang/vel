#[derive(Clone, Copy, Debug)] struct Unit; #[derive(Clone, Copy, Debug)] struct E {}
#[derive(Clone, Copy, Debug)] enum Never {}
#[derive(Clone, Copy, Debug)] struct G<T: Copy, const N: usize>([T; N]);
fn main() { let g = G([Unit; 3]); let h = g; println!("{:?} {:?} {:?}", g, h, E {}); }
