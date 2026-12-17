#[derive(Debug, Default)] struct B<const N: usize>;
#[derive(Debug)] struct W<T, const N: usize>(T);
#[derive(Debug)] struct L<'a, T, const F: bool>(&'a T);
#[derive(Debug)] enum E<const K: u8> { A, V(u8) }
impl<const N: usize> B<N> { fn n(&self) -> usize { N } }
impl B<3> { fn three(&self) -> &'static str { "three" } }
fn main() {
    let b = B::<3>; println!("{} {}", b.n(), b.three());
    let w = W::<u8, 7>(1); println!("{:?}", w);
    let w2: W<i64, 2> = W::<_, 2>(5); println!("{:?}", w2);
    let x = 9; let l = L::<'_, i32, true>(&x); println!("{:?}", l);
    let e = E::<4>::V(1); let f: E<4> = E::A; println!("{:?} {:?}", e, f);
    println!("{}", B::<{ 2 + 3 }>.n());
    let v = vec![B::<1>, B]; println!("{:?}", v.len());
    let d: B<8> = Default::default(); println!("{}", d.n());
}
