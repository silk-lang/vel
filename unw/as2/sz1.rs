use std::mem::size_of_val;
async fn leaf() -> u32 { 1 }
async fn one(x: u64) -> u64 { let y = leaf().await; x + y as u64 }
async fn two() -> u32 { let a = [0u8; 100]; leaf().await; let b = [1u8; 50]; leaf().await; a[0] as u32 + b[0] as u32 }
async fn seq() -> u32 { let a = [0u8; 100]; leaf().await; drop(a); let b = [1u8; 100]; leaf().await; b[0] as u32 }
fn main() {
    println!("{}", size_of_val(&leaf()));
    println!("{}", size_of_val(&one(3)));
    println!("{}", size_of_val(&two()));
    println!("{}", size_of_val(&seq()));
    println!("{}", size_of_val(&async {}));
    let v = vec![1u8];
    println!("{}", size_of_val(&async move { v.len() }));
}
