fn main() {
    let r = 3u8..9;
    let fail = || { panic!("empty {:?}", r) };
    let a = Some(4u8).unwrap_or_else(fail);
    let b: i32 = None.unwrap_or_else(|| std::process::exit(0));
    println!("{} {}", a, b);
}
