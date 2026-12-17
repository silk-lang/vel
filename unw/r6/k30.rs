fn main() {
    println!("{:?}", String::from_utf8(vec![0xff, 0x41]).is_err());
}
