fn main() {
    let s = "the quick brown fox jumps over the lazy dog";
    println!("{}", s.to_uppercase());
    println!("{}", ["a", "b", "c"].join("-"));
    println!("{}", ["a", "b"].concat());
    println!("{:?}", vec!["x".to_string(), "y".to_string()].join(", "));
    println!("{}", String::from_utf8(vec![104, 105]).unwrap());
    println!("{:?}", String::from_utf8(vec![0xff, 0x41]).is_err());
}
