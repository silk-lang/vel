use std::panic::catch_unwind as cu;
use std::panic::AssertUnwindSafe as A;
fn main() {
    let b = std::hint::black_box;
    let mut v = vec![1, 2, 3];
    let _ = cu(A(|| { v.drain(b(2)..b(1)); }));
    let _ = cu(A(|| { v.drain(b(1)..b(9)); }));
    let _ = cu(A(|| { v.drain(b(9)..); }));
    let _ = cu(A(|| { v.drain(b(9)..b(8)); }));
    let _ = cu(A(|| { v.drain(..=b(usize::MAX)); }));
    let _ = cu(A(|| { v.drain((std::ops::Bound::Excluded(b(usize::MAX)), std::ops::Bound::Unbounded)); }));
}
