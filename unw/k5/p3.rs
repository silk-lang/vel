fn g<const N: usize>() -> usize { const M: usize = N; M }
fn main() { g::<3>(); }
