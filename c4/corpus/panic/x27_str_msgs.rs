use std::hint::black_box as b;
fn msg(f: impl FnOnce() + std::panic::UnwindSafe) {
    let e = std::panic::catch_unwind(f).unwrap_err();
    println!("{}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap());
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let st = "héllo";
    msg(|| { let _ = &st[b(7)..b(9)]; });
    msg(|| { let _ = &st[b(7)..b(2)]; });
    msg(|| { let _ = &st[b(2)..b(9)]; });
    msg(|| { let _ = &st[b(2)..b(1)]; });
    msg(|| { let _ = &st[b(4)..b(2)]; });
    msg(|| { let _ = &st[b(2)..b(2)]; });
    msg(|| { let _ = &st[b(1)..b(9)]; });
    msg(|| { let _ = &st[..=b(9)]; });
    msg(|| { let _ = &st[b(3)..=b(1)]; });
    msg(|| { let _ = &st[..=b(usize::MAX)]; });
    let e = "a😀b";
    msg(|| { let _ = &e[b(2)..]; });
    msg(|| { let _ = &e[b(1)..b(3)]; });
    let mut o = String::from("héllo");
    msg(move || { let _ = &mut o[b(2)..]; });
    let long = "é".repeat(300);
    msg(|| { let _ = &long[b(1)..]; });
    msg(|| { let _ = st.split_at(b(9)); });
    msg(|| { let _ = st.is_char_boundary(b(2)); panic!("ok") });
    msg(|| { let mut s = String::from("héllo"); s.insert(b(2), 'x'); });
    msg(|| { let mut s = String::from("héllo"); s.truncate(b(2)); });
    msg(|| { let mut s = String::from("héllo"); s.remove(b(2)); });
    msg(|| { let mut s = String::from("héllo"); s.drain(b(2)..); });
    msg(|| { let mut s = String::from("héllo"); s.replace_range(b(2).., "x"); });
    msg(|| { let mut s = String::from("hé"); s.split_off(b(2)); });
}
