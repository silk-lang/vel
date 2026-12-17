trait L {} trait Loc {} impl<T: Loc> L for T {} impl L for Vec<u8> {}
fn main() {}
