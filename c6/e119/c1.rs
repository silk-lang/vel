trait L {} impl<T: std::fmt::Display> L for T {} impl L for Vec<u8> {}
fn main() {}
