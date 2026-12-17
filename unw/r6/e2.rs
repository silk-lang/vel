fn main() {
    let num = 255; println!("{}", num.to_string() + &format!("{:x}", num));
    println!("{:?}", "a".cmp("B"));
}
