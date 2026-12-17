fn call_once<F: FnOnce() -> String>(f: F) -> String { f() }
fn call_mut<F: FnMut() -> i32>(mut f: F) -> i32 { f(); f(); f() }
fn call<F: Fn(i32) -> i32>(f: &F, x: i32) -> i32 { f(x) }
fn make_counter() -> impl FnMut() -> u32 { let mut c = 0; move || { c += 1; c } }
fn boxed(n: i32) -> Box<dyn Fn(i32) -> i32> { if n > 0 { Box::new(move |x| x * n) } else { Box::new(|x| -x) } }
fn compose<A, B, C>(f: impl Fn(A) -> B, g: impl Fn(B) -> C) -> impl Fn(A) -> C { move |x| g(f(x)) }
struct Drop1(&'static str);
impl Drop for Drop1 { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let s = String::from("owned");
    println!("{}", call_once(move || s + "!"));
    let mut n = 0;
    println!("{}", call_mut(|| { n += 1; n }));
    println!("{}", n);
    let k = 3;
    println!("{}", call(&|x| x * k, 5));
    let mut c = make_counter(); c(); c();
    println!("{}", c());
    let fs: Vec<Box<dyn Fn(i32) -> i32>> = vec![boxed(2), boxed(-1), Box::new(|x| x + 100)];
    println!("{:?}", fs.iter().map(|f| f(7)).collect::<Vec<_>>());
    let h = compose(|x: i32| x + 1, |y: i32| format!("<{}>", y));
    println!("{}", h(41));
    let mut v = vec![1, 2, 3];
    let mut push = |x| v.push(x);
    push(4); push(5);
    println!("{:?}", v);
    let d = Drop1("captured");
    let f = move || println!("using {}", d.0);
    f(); f();
    println!("before drop");
    drop(f);
    println!("after drop");
    let mut counters = vec![0; 3];
    for i in 0..3 { let mut bump = || counters[i] += i + 1; bump(); bump(); }
    println!("{:?}", counters);
    let strs = vec!["a".to_string(), "b".to_string()];
    let lens: Vec<usize> = strs.iter().map(String::len).collect();
    let joined = strs.into_iter().fold(String::new(), |acc, s| acc + &s);
    println!("{:?} {}", lens, joined);
    let fnptr: fn(i32) -> i32 = |x| x * 2;
    println!("{}", [1, 2].map(fnptr).iter().sum::<i32>());
    let add = |a: i32, b: i32| -> i32 { a + b };
    println!("{}", add(2, 3));
    let mut st = String::new();
    { let mut app = |c: char| st.push(c); app('x'); app('y'); }
    println!("{}", st);
}
