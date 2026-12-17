fn main() {
    let mut v = vec![3i32, 1, 2]; v.sort_by(|a, b| b.cmp(a)); println!("{:?}", v);
    let a = &5; let b = &3; println!("{:?}", a.cmp(b));
    let x = 5; let y = 3; println!("{:?} {}", x.cmp(&y), x.max(y));
}
