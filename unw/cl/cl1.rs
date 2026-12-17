fn cap(x: u8) -> impl Fn() -> u8 + Clone { move || x + 1 }
fn main() {
    let c = cap(5u8);
    let d = c.clone();
    println!("{} {}", c(), d());
    let s = String::from("abc");
    let e = move || s.len();
    let f = e.clone();
    println!("{} {}", e(), f());
    let v = vec![1u32, 2, 3];
    let g = move |k: usize| v[k];
    let h = g.clone();
    drop(g);
    println!("{}", h(2));
    let t = (7u16, String::from("xy"));
    let i = move || t.0 as usize + t.1.len();
    let j = i.clone();
    println!("{} {}", i(), j());
}
