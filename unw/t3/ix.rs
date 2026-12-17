use std::collections::HashMap;
fn main() {
    let v: Vec<i32> = vec![1];
    let a = [1, 2];
    let i = std::hint::black_box(5);
    let _ = std::panic::catch_unwind(|| v[i]);
    let _ = std::panic::catch_unwind(|| a[i]);
    let _ = std::panic::catch_unwind(|| &v[1..i]);
    let _ = std::panic::catch_unwind(|| { let s = "abc"; &s[0..i] });
    let mut w = vec![1];
    let _ = std::panic::catch_unwind(move || { w[i] = 3; });
    let m: HashMap<i32, i32> = HashMap::new();
    let _ = std::panic::catch_unwind(|| m[&3]);
    let _ = std::panic::catch_unwind(|| (v)  [i]);
}
