struct M; impl From<M> for Vec<u8> { fn from(_: M) -> Self { Vec::new() } }
fn main() {}
