struct P { x: i32, y: i32, z: i32 }
#[derive(Debug)] struct Q { a: u8, b: u8 }
struct T(i32, i32);
fn must() -> Result<i32, String> { Ok(1) }
#[must_use] fn mu() -> i32 { 3 }
fn main() {
    let p = P { x: 1, y: 2, z: 3 };
    println!("{}", p.x);
    let q = Q { a: 1, b: 2 }; println!("{:?}", q);
    let t = T(1, 2); println!("{}", t.0);
    let mut v = 5; v = 6; println!("{}", v);
    let mut w = 1; w = 2;
    must();
    mu();
    let mut k = 0; k += 1;
    let s = String::new(); s.len();
    Some(3).map(|x| x + 1);
    vec![1].iter().map(|x| x + 1);
}
