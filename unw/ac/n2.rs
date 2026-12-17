fn fnonly<F: Fn() -> usize>(f: F) -> usize { f() + f() }
fn main() {
    let s = String::from("abc");
    let c = || { let d = move || s.len(); d() };
    println!("{}", fnonly(c));
    println!("{}", s);
}
