fn main() {
    let v: Vec<i32> = Vec::new();
    let o = Some(v);
    println!("{}", o.is_some());
    let o2: Option<Vec<u8>> = None;
    println!("{}", o2.is_none());
    println!("{}", std::mem::size_of::<Option<Vec<i32>>>());
}
