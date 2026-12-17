struct S; trait T { fn f(&self) where Self: Clone {} } impl T for S {} fn main() { S.f(); }
