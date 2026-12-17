fn main() {
    let x: Option<Vec<i32>> = Some(Vec::new());
    println!("{} {}", x.is_some(), std::mem::size_of::<Option<Vec<i32>>>());
    let v: Vec<i32> = Vec::new();
    let y = Some(v); println!("{}", y.is_some());
    let z: Option<Vec<i32>> = Some(Vec::with_capacity(4)); println!("{}", z.is_some());
    let w: Option<String> = Some(String::new()); println!("{}", w.is_some());
    let u: Option<Vec<u8>> = Some(vec![]); println!("{}", u.is_some());
}
