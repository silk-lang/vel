struct D(i32);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn f() -> impl std::future::Future<Output = i32> { async { 1 } }
fn main() { let _ = f(); }
