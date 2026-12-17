fn apply_n(f: &dyn Fn(u64) -> u64, n: usize, x: u64) -> u64 { (0..n).fold(x, |a, _| f(a)) }
fn fact(n: u64) -> u64 { if n == 0 { 1 } else { n * fact(n - 1) } }
fn ack(m: u64, n: u64) -> u64 { match (m, n) { (0, n) => n + 1, (m, 0) => ack(m - 1, 1), (m, n) => ack(m - 1, ack(m, n - 1)) } }
fn memo_fib(n: usize, memo: &mut Vec<Option<u64>>) -> u64 { if let Some(v) = memo[n] { return v; } let r = if n < 2 { n as u64 } else { memo_fib(n - 1, memo) + memo_fib(n - 2, memo) }; memo[n] = Some(r); r }
fn main() {
    println!("{}", apply_n(&|x| x * 3, 5, 1));
    let ops: [(&str, fn(u64) -> u64); 2] = [("fact", fact), ("double", |x| x * 2)];
    for (n, f) in ops.iter() { println!("{} {}", n, f(10)); }
    println!("{}", ack(2, 3));
    let mut memo = vec![None; 91];
    println!("{}", memo_fib(90, &mut memo));
    fn inner(x: i32) -> i32 { x - 1 }
    println!("{}", inner(0));
    let sorter: fn(&mut [i32]) = <[i32]>::sort;
    let mut v = [3, 1, 2]; sorter(&mut v); println!("{:?}", v);
    let m = i32::max; println!("{}", m(3, 9));
    let f = str::len; println!("{}", f("four"));
    let to_s = ToString::to_string; let s: String = to_s(&5); println!("{}", s);
    let parse = str::parse::<u8>; println!("{:?}", parse("12"));
    let some = Some; println!("{:?}", [1, 2].map(some));
}
