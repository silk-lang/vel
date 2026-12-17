async fn f() -> u32 { 1 }
fn sync() -> u32 { f().await }
fn main() { let _ = sync(); }
