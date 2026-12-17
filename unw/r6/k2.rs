fn main() {
    let a = ["a", "b"];
    let s: String = a.concat();
    let s2: String = a[..].concat();
    let v = [vec![1], vec![2]].concat();
    println!("{} {} {:?}", s, s2, v);
}
