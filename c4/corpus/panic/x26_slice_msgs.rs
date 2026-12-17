use std::hint::black_box as b;
fn msg(f: impl FnOnce() + std::panic::UnwindSafe) {
    let r = std::panic::catch_unwind(f);
    let e = r.unwrap_err();
    let s = e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap();
    println!("{}", s);
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let v = vec![1, 2, 3, 4, 5];
    let s: &[i32] = &v;
    msg(|| { let _ = &s[b(3)..b(1)]; });
    msg(|| { let _ = &s[b(7)..b(1)]; });
    msg(|| { let _ = &s[b(7)..b(9)]; });
    msg(|| { let _ = &s[b(1)..b(9)]; });
    msg(|| { let _ = &s[b(7)..]; });
    msg(|| { let _ = &s[..b(9)]; });
    msg(|| { let _ = &s[b(2)..=b(9)]; });
    msg(|| { let _ = &s[b(2)..=b(5)]; });
    msg(|| { let _ = &s[b(4)..=b(2)]; });
    msg(|| { let _ = &s[..=b(5)]; });
    msg(|| { let _ = &s[..=b(usize::MAX)]; });
    msg(|| { let _ = &s[b(1)..=b(usize::MAX)]; });
    msg(|| { let _ = s[b(9)]; });
    let st = "héllo";
    msg(|| { let _ = &st[b(0)..b(2)]; });
    msg(|| { let _ = &st[b(2)..]; });
    msg(|| { let _ = &st[b(3)..b(1)]; });
    msg(|| { let _ = &st[b(0)..b(9)]; });
    msg(|| { let _ = &st[b(9)..]; });
    msg(|| { let _ = &st[..b(2)]; });
    msg(|| { let _ = &st[b(1)..=b(1)]; });
    let mut m = vec![1, 2, 3];
    msg(move || { let _ = &mut m[b(2)..b(5)]; });
    msg(|| { let _ = st.split_at(b(2)); });
    msg(|| { let _ = s.split_at(b(9)); });
    msg(|| { let mut x = vec![1, 2]; x.drain(b(1)..b(5)); });
    msg(|| { let _ = s.chunks(b(0)); });
    msg(|| { let mut a = [1, 2, 3]; a.copy_from_slice(&[1, 2]); });
}
