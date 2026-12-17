use std::mem::size_of_val;
use std::future::Future;
async fn leaf() -> u32 { 1 }
async fn leaf_big() -> [u8; 64] { [0; 64] }
async fn take_ref(x: &[u8]) -> usize { leaf().await; x.len() }
async fn f1() -> usize { let v = vec![1u8; 4]; take_ref(&v).await + take_ref(&v[1..]).await }
async fn f2(x: u64) -> u64 { let a = leaf_big().await; let b = leaf_big().await; x + a[0] as u64 + b[1] as u64 }
async fn f3() -> Result<u32, String> { let s: Result<u32, String> = Ok(leaf().await); let t = s?; let u = [t as u16; 9]; leaf().await; Ok(u[0] as u32) }
async fn f4(c: bool) -> u32 { if c { let a = [1u64; 3]; leaf().await; a[0] as u32 } else { let b = [2u32; 7]; leaf().await; leaf().await; b[6] } }
async fn f5() -> u32 { let mut s = 0; while s < 3 { let x = (s, [0u8; 17]); s += leaf().await + x.1[0] as u32; } s }
async fn f6() -> u32 { let a = String::from("x"); let b = leaf_big().await; drop(a); let c = String::from("y"); leaf().await; b[0] as u32 + c.len() as u32 }
async fn f7(v: Vec<u32>) -> u32 { let mut t = 0; for x in v.iter() { t += x + leaf().await; } t }
async fn f8() -> u32 { let x = Box::new(5u32); let y = &*x; leaf().await; let z = [*y as u8; 33]; leaf().await; z[0] as u32 }
async fn f9() -> u8 { let a = [1u8; 10]; let b = [2u8; 20]; leaf().await; let c = [3u8; 30]; leaf().await; let d = [4u8; 40]; leaf().await; a[0] + b[0] + c[0] + d[0] }
async fn f10() -> u8 { let a = [1u8; 10]; leaf().await; { let b = [2u8; 20]; leaf().await; let _ = b[0]; } { let c = [3u8; 30]; leaf().await; let _ = c[0]; } a[0] }
async fn f11() -> u64 { let x: u8 = 1; leaf().await; let y: u64 = 2; leaf().await; let z: u16 = 3; leaf().await; x as u64 + y + z as u64 }
async fn f12(o: Option<String>) -> usize { match o { Some(s) => { leaf().await; s.len() } None => { let v = vec![1]; leaf().await; v.len() } } }
fn f13() -> impl Future<Output = u32> { let k = 5u32; async move { let a = [k; 5]; leaf().await; let b = [k as u8; 3]; leaf().await; a[0] + b[0] as u32 } }
async fn f14<T: Default + Clone>(t: T) -> T { let a = t.clone(); leaf().await; let b = T::default(); leaf().await; drop(b); a }
async fn f15() -> u32 { let fut = leaf(); let fut2 = leaf(); fut.await + fut2.await }
async fn f16() -> u32 { let mut n = 0; for _ in 0..3 { n += f4(n % 2 == 0).await; } n }
fn main() {
    println!("{} {} {} {} {} {} {} {}", size_of_val(&f1()), size_of_val(&f2(1)), size_of_val(&f3()), size_of_val(&f4(true)), size_of_val(&f5()), size_of_val(&f6()), size_of_val(&f7(vec![])), size_of_val(&f8()));
    println!("{} {} {} {} {} {} {} {}", size_of_val(&f9()), size_of_val(&f10()), size_of_val(&f11()), size_of_val(&f12(None)), size_of_val(&f13()), size_of_val(&f14(1u64)), size_of_val(&f14(String::new())), size_of_val(&f15()));
    println!("{} {}", size_of_val(&f16()), size_of_val(&take_ref(&[])));
}
