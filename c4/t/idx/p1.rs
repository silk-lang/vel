use std::collections::HashMap;
struct P { x: i32 }
fn main() {
    let v = vec![1, 2, 3];
    let a = [4u8, 5, 6];
    let s = "hello";
    let mut m = HashMap::new();
    m.insert("k", 9);
    let p = P { x: 7 };
    let r = &&p;
    let t = (1, (2, 3));
    println!("{} {} {} {} {} {} {}", v[1], a[2], &s[1..3], m["k"], r.x, (t.1).1, v[..2].len());
}
