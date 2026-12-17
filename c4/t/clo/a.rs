fn main() {
    let c = |x| x + 1;
    println!("{}", c(2));
    let v = (0..4).map(|i| i * 2).collect::<Vec<_>>();
    println!("{:?}", v);
}
