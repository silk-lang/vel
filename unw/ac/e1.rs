fn main() {
    let v = vec![1];
    let c = || &v;
    let s = String::from("s");
    let d = move || s.len();
    let mut n = 0;
    let mut e = || { n += 1; n };
    let w = vec![2];
    let f = || &w[0];
    println!("{} {} {} {}", c().len(), d(), e(), f());
    let b = Box::new(3);
    let g = move || *b + 1;
    println!("{}", g());
}
