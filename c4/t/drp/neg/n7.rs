struct S; impl Drop for S { fn drop(&mut self) {} } fn main() { let mut s = S; <S as Drop>::drop(&mut s); }
