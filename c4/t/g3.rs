fn goi<T, F: FnOnce() -> T>(s: &mut Option<T>, f: F) -> &mut T {
    if let None = *s {
        *s = Some(f());
    }
    match *s {
        Some(ref mut v) => v,
        None => panic!("none!"),
    }
}
fn goi2(s: &mut Option<Vec<i32>>) -> bool {
    if let None = *s { *s = Some(Vec::new()); }
    s.is_some()
}
fn main() {
    let mut a: Option<i32> = None; *goi(&mut a, || 1) += 1; println!("{:?}", a);
    let mut c: Option<Vec<i32>> = None; println!("{}", goi2(&mut c));
    let mut b: Option<Vec<i32>> = None; goi(&mut b, Vec::new).push(1); println!("{:?}", b);
}
