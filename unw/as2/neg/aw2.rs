async fn f() -> u32 { 1 }
async fn g() -> u32 { let c = || f().await; 0 }
fn main() { let _ = g(); }
