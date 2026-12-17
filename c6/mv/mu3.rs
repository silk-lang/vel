fn main() { let mut v = vec![1]; let r = &mut v; let n = v.len(); r.push(n); let mut a = [1, 2]; let q = &mut a; let b = a[0]; q[1] = b; }
