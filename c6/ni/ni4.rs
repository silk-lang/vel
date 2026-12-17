trait H { const K: usize; }
trait T { const A: usize = 1; const B: usize = Self::A + 1; }
struct Z<Q>(Q);
impl<Q: H> T for Z<Q> { const A: usize = Q::K * 10; }
struct P; impl H for P { const K: usize = 4; }
fn main() { let v = [0u8; <Z<P> as T>::B]; println!("{} {}", v.len(), <Z<P> as T>::B); }
