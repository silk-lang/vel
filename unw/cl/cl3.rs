fn main() {
    let t = (String::from("ab"), 3u8, vec![1, 2]);
    let u = t.clone();
    drop(t);
    println!("{:?}", u);
    let a = [String::from("x"), String::from("yz")];
    let b = a.clone();
    drop(a);
    println!("{:?}", b);
}
