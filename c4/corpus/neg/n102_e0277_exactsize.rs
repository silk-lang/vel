struct Fib { a: u64, b: u64 }
impl Iterator for Fib {
    type Item = u64;
    fn next(&mut self) -> Option<u64> { let r = self.a; self.a = self.b; self.b += r; Some(r) }
}
struct Countdown(u32);
impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0 + 1) } }
    fn size_hint(&self) -> (usize, Option<usize>) { (self.0 as usize, Some(self.0 as usize)) }
}
impl ExactSizeIterator for Countdown {}
impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> { None }
}
struct Grid { w: usize, h: usize }
impl<'a> IntoIterator for &'a Grid {
    type Item = (usize, usize);
    type IntoIter = Box<dyn Iterator<Item = (usize, usize)> + 'a>;
    fn into_iter(self) -> Self::IntoIter { Box::new((0..self.h).flat_map(move |y| (0..self.w).map(move |x| (x, y)))) }
}
fn evens() -> impl Iterator<Item = u32> { (0..).filter(|x| x % 2 == 0) }
fn main() {
    println!("{:?}", Fib { a: 0, b: 1 }.take(15).collect::<Vec<_>>());
    println!("{:?}", Fib { a: 0, b: 1 }.skip_while(|&x| x < 100).step_by(2).take(3).collect::<Vec<_>>());
    let c = Countdown(5);
    println!("{} {:?}", c.len(), c.size_hint());
    println!("{:?}", Countdown(4).collect::<Vec<_>>());
    println!("{:?}", Countdown(4).zip(evens()).collect::<Vec<_>>());
    let g = Grid { w: 2, h: 2 };
    for p in &g { print!("{:?} ", p); }
    println!();
    println!("{}", (&g).into_iter().count());
    let mut it = evens();
    println!("{:?} {:?}", it.next(), it.nth(3));
    println!("{:?}", it.by_ref().take(2).collect::<Vec<_>>());
    println!("{:?}", it.next());
    let mut v = vec![1, 2, 3];
    for x in v.iter_mut() { *x *= 3; }
    for x in &mut v { *x += 1; }
    println!("{:?}", v);
    let s: Vec<_> = v.iter().map(|x| x * 2).rev().collect();
    println!("{:?}", s);
    let sum: u32 = Countdown(3).chain(Countdown(2)).sum();
    println!("{}", sum);
    let mut it2 = (1..=3).into_iter();
    println!("{:?} {:?} {:?}", it2.next_back(), it2.next(), it2.len());
    let r = 1..=0; println!("{} {:?}", r.is_empty(), r.clone().next());
    println!("{:?}", (5..1).collect::<Vec<i32>>());
    println!("{}", (1..10).rev().skip(2).step_by(3).map(|x| x.to_string()).collect::<String>());
}
