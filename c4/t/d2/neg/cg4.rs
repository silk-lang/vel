struct B<const N: bool>;
fn main() { let _: B<true> = B::<false>; }
