fn main() {
    let v = vec![1];
    let c = || &v;
    let r = c();
    drop(v);
    println!("{}", r.len());
}
