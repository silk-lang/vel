unsafe trait T { }
struct S<A>(A);
impl<A> T for S<A> {}
fn main() {}
