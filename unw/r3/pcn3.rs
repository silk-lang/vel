trait Tr { fn f(x: u32) -> u32; }
struct H<W>(std::marker::PhantomData<W>);
impl<W> H<W> { const T: fn(u32) -> u32 = <W as Tr>::f; }
fn main() {}
