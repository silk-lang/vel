struct W<'a>(&'a i32);
fn f(x: &i32) -> i32 { let y: W<'_> = W(x); *y.0 }
fn g(x: &i32) -> i32 { let z = Some(x); let y: Option<&i32> = z; *y.unwrap() }
fn h() -> i32 { let v = 5; let y: Option<&'static i32> = Some(&5); let _w: W<'static> = W(&7); *y.unwrap() + v }
static S: i32 = 3;
fn k(x: &i32) -> i32 { let y: Vec<&'static i32> = vec![&S]; *y[0] + *x }
fn main() { println!("{} {} {} {}", f(&1), g(&2), h(), k(&4)); }
