struct D(u8);
impl Drop for D { fn drop(&mut self) {} }
async fn af() -> D { D(1) }
fn main() { let _f = af(); }
