trait Mk<U: Clone> {
    fn it<V: Clone>(&self, u: U, v: V) -> impl Iterator<Item = (U, V)>;
    fn twice(&self) -> impl Iterator<Item = u32> { vec![1u32, 2].into_iter().map(|x| x * 2) }
}
struct A(usize);
impl<U: Clone> Mk<U> for A {
    fn it<V: Clone>(&self, u: U, v: V) -> impl Iterator<Item = (U, V)> { std::iter::repeat((u, v)).take(self.0) }
}
struct B<T>(T);
impl<T: Clone + Into<u64>> B<T> {
    fn many(&self, n: usize) -> impl Iterator<Item = u64> + '_ { (0..n).map(move |i| self.0.clone().into() + i as u64) }
}
fn use_mk<M: Mk<i8>>(m: &M) -> usize { m.it(3i8, "x").count() + m.twice().sum::<u32>() as usize }
fn main() {
    let a = A(2);
    let v: Vec<(i8, &str)> = a.it(1i8, "a").collect();
    println!("{:?} {}", v, use_mk(&a));
    println!("{:?}", B(5u8).many(3).collect::<Vec<_>>());
    println!("{:?}", <A as Mk<u16>>::twice(&a).collect::<Vec<_>>());
}
