fn f(x: i32) -> i32 { x }
fn main() {
    let p: fn(i32) -> i32 = f;
    let s = format!("{:?}", p);
    println!("{}", s.starts_with("0x"));
    println!("{}", format!("{:p}", p).starts_with("0x"));
    let q: Option<fn(i32) -> i32> = Some(f);
    println!("{}", format!("{:?}", q).starts_with("Some(0x"));
    println!("{}", p == (f as fn(i32) -> i32));
}
