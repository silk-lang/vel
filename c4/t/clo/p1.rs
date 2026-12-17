use std::ops::Add;
#[derive(Debug, Clone, Copy, PartialEq)]
struct V(i32, i32);
impl Add for V { type Output = V; fn add(self, o: V) -> V { V(self.0 + o.0, self.1 + o.1) } }
impl Add<i32> for V { type Output = V; fn add(self, o: i32) -> V { V(self.0 + o, self.1 + o) } }
fn apply<F: Fn(i64) -> i64>(f: F) -> i64 { f(10) }
fn main() {
    let c = |x| x + 1;
    println!("{}", c(2));
    let d = |a, b| a * b - 3;
    println!("{}", d(4u8, 5));
    let e = |p| p + V(1, 1);
    println!("{:?}", e(V(2, 3)));
    let f = |p| p + 7;
    println!("{:?}", f(V(0, 1)));
    let g = |x| x / 2.0;
    println!("{}", g(5.0f32));
    let h = |x| x << 2;
    println!("{}", h(3u16));
    let k = |x| x & 0xF0;
    println!("{}", k(0xABu8));
    let r = |x: &i32| x + 1;
    println!("{}", r(&41));
    println!("{}", apply(|x| x * x + 1));
    let s: Vec<String> = vec!["a".to_string()].into_iter().map(|s| s + "!").collect();
    println!("{:?}", s);
    let sq = |x| x * x;
    let t: u64 = sq(3u64);
    println!("{}", t);
    let m = |x| { let y = x - 1; y * 2 };
    println!("{}", m(10i8));
    let w = |x| x % 3 == 0;
    println!("{}", w(9));
    let nested = |x| (|y| y + 1)(x) + 1;
    println!("{}", nested(1));
}
