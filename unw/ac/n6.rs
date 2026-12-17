fn main() {
    let mut v = vec![1];
    let r = &mut v;
    let c = || { let d = move || r.push(2); d() };
    c();
    println!("{:?}", v);
}
