static S: i32 = 7;
const C: &i32 = &8;
fn f(x: &'static i32) -> i32 { *x }
fn g(x: &'static str) -> usize { x.len() }
fn h(x: &'static [i32]) -> usize { x.len() }
fn main() {
    let lit = "abc";
    println!("{} {} {} {}", f(&5), f(&S), f(C), g(lit));
    println!("{} {}", g("x"), h(&[1, 2, 3]));
    let leaked: &'static i32 = Box::leak(Box::new(9));
    println!("{}", f(leaked));
    let s = String::from("hi");
    let l: &'static str = Box::leak(s.into_boxed_str());
    println!("{}", g(l));
}
