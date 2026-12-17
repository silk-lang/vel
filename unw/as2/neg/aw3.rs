async fn f() -> u32 { 1 }
fn main() { let x = async { 1 }; let _ = x.await; }
