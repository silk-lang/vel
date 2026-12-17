use std::hint::black_box as b;
fn msg(f: impl FnOnce() + std::panic::UnwindSafe) {
    let e = std::panic::catch_unwind(f).unwrap_err();
    println!("{}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap());
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    msg(|| { let mut a = vec![String::new()]; a.clone_from_slice(&[]); });
    msg(|| { let mut a = [1, 2, 3]; a.copy_within(0..2, b(2)); });
    msg(|| { let mut a = [1, 2, 3]; a.rotate_right(b(4)); });
    msg(|| { let mut a = [1, 2, 3]; a.swap(b(4), b(0)); });
    msg(|| { let mut a = [1, 2, 3]; a.copy_within(b(2)..b(1), 0); });
    msg(|| { let mut a = [1, 2, 3]; a.copy_within(b(4).., 0); });
    let mut s = String::from("héllo");
    msg(move || { let _ = &mut s[b(1)..b(2)]; });
    let mut v = vec![1, 2, 3];
    msg(move || { let _ = &mut v[b(1)..=b(3)]; });
    let mut w = vec![1, 2, 3];
    msg(move || { let _ = &mut w[b(3)..]; let _ = &mut w[b(4)..]; });
    let a = "aé";
    msg(|| { let _ = &a[..=b(1)]; });
    msg(|| { let _ = &a[b(2)..=b(2)]; });
    msg(|| { let _ = &a[b(3)..=b(2)]; });
    msg(|| { let _ = &a[b(4)..=b(2)]; });
    let e = [0u8; 0];
    msg(|| { let _ = &e[b(1)..]; });
    msg(|| { let _ = &e[..=b(0)]; });
    msg(|| { let _ = "".split_at(b(1)); });
    msg(|| { let _ = &"x"[..b(usize::MAX)]; });
}
