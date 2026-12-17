fn main() {
    println!("{:?}", "x".parse::<f64>());
    println!("{:?}", "".parse::<f32>());
    println!("{:#?}", "".parse::<f32>());
    println!("{:?}", "ab".parse::<char>());
    println!("{:?}", "".parse::<char>());
    println!("{:#?}", "ab".parse::<char>().unwrap_err());
    println!("{:?}", "1.5".parse::<f64>());
    let e = "q".parse::<i32>().unwrap_err(); println!("{:?} {}", e, e);
    let b = "yes".parse::<bool>().unwrap_err(); println!("{:?} {}", b, b);
}
