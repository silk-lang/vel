async fn leaf() -> u32 { 1 }
async fn seq() -> u32 { let a = [0u8; 100]; leaf().await; drop(a); let b = [1u8; 100]; leaf().await; b[0] as u32 + a[1] as u32 }
fn main() { let _ = seq(); }
