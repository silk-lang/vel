trait T {} struct S; impl T for S {} fn main() { let b = std::cell::Cell::new(S) as std::cell::Cell<dyn T>; }
