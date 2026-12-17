fn main() {
    let bs: &[u8] = b"abC1";
    println!("{:?}", bs.to_ascii_uppercase());
    println!("{:?}", bs.to_ascii_lowercase());
    let v = vec![b'x', b'Y'];
    println!("{:?}", v.to_ascii_uppercase());
    let arr = *b"Hi!";
    println!("{:?}", arr.to_ascii_lowercase());
    let up: Vec<u8> = b"q".to_ascii_uppercase();
    println!("{}", String::from_utf8(up).unwrap());
    println!("{:?}", "MiX".as_bytes().to_ascii_lowercase());
}
