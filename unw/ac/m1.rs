fn main() {
    let v: Vec<u8> = (0..3).map(|_| 1).collect();
    println!("{}", v.len());
}
