fn main() {
    let s = String::from("abc");
    let c = || async move { s.len() };
    let f = c();
    let g = c();
    drop((f, g));
}
