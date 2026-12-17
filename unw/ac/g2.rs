fn main() {
    let v = vec![1];
    let c = || async { v.len() };
    let f = c();
    drop(v);
    let _ = f;
}
