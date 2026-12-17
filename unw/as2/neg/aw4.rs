async fn f() -> u32 { 1 }
async fn g() -> u32 { fn inner() -> u32 { f().await } inner() }
fn main() { let _ = g(); }
