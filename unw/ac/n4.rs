fn main() {
    let s = String::from("abc");
    let n = 5;
    let v = vec![1, 2];
    let r = &v;
    let c = || { let d = move || s.len() + n + r.len(); d() };
    println!("{}", c());
    println!("{} {}", n, v.len());
    let mut m = 1;
    let mut c2 = || { let mut d = move || { m += 1; m }; d() };
    println!("{} {}", c2(), c2());
    println!("{}", m);
    let t = String::from("t");
    let c3 = || { let d = || t.len(); d() };
    println!("{} {} {}", c3(), c3(), t);
    let p = (String::from("a"), String::from("b"));
    let c4 = || { let d = move || p.0.len(); d() };
    println!("{} {}", c4(), p.1);
}
