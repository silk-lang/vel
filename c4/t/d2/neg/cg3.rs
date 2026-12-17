struct B<const N: usize>;
impl B<3> { fn three(&self) {} }
fn main() { B::<4>.three(); }
