fn fnonly<F: Fn() -> usize>(f: F) -> usize { f() + f() }
fn main() {
    let s = String::from("abc");
    let c = || { drop(s); 1 };
    println!("{}", fnonly(c));
}
