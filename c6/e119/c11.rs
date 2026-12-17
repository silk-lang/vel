trait L {} impl<T: std::error::Error> L for T {} impl L for &str {}
fn main() {}
