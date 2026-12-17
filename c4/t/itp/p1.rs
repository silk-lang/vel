fn evens() -> impl Iterator<Item = u32> { (0..).filter(|x| x % 2 == 0) }
fn sq() -> impl Iterator<Item = u64> { (0..3).map(|x| x + 1) }
fn main() {
    println!("{:?}", evens().take(3).collect::<Vec<_>>());
    println!("{:?}", sq().collect::<Vec<_>>());
    println!("{:?}", (0..5).zip(5..).map(|(a, b)| a * b).collect::<Vec<_>>());
    println!("{}", (1..=4).map(|x| x * x).rev().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    let mut c = (0..3).chain(10..12); println!("{:?} {:?}", c.next(), c.last());
    let s: i64 = (1..4).chain(7..9).map(|x| x * 2).sum(); println!("{}", s);
    let v: Vec<(u8, i16)> = (0..3).zip(-3..0).collect(); println!("{:?}", v);
    let w = (0..4).map(|x| x * 3).filter(|x| x % 2 == 0).skip(1).peekable().next(); println!("{:?}", w);
    let e: Vec<_> = (1..4).flat_map(|x| (0..x).map(move |y| y * x)).collect(); println!("{:?}", e);
    let (l, r): (Vec<_>, Vec<_>) = (0..6).partition(|x| x % 3 == 0); println!("{:?} {:?}", l, r);
    let m = (0..5).map(|x| x - 2).max_by_key(|x| x * x); println!("{:?}", m);
    let t = (1..3).zip((5..7).rev()).fold(0, |acc, (a, b)| acc + a * b); println!("{}", t);
    let big: u128 = (1..=3).map(|x| x * 1000000000000).sum(); println!("{}", big);
    let it = (0..3).enumerate().map(|(i, x)| i as i32 + x); println!("{:?}", it.collect::<Vec<_>>());
    let cy: Vec<_> = (0..2).cycle().take(5).collect(); println!("{:?}", cy);
    let sc: Vec<_> = (1..5).scan(0, |st, x| { *st += x; Some(*st) }).collect(); println!("{:?}", sc);
}
