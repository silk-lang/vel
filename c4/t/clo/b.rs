fn main() {
    let v = (0..4).map(|i| i * 2).collect::<Vec<_>>();
    println!("{:?}", v);
}
