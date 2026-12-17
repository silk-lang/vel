fn main() {
    let name = "vel"; let n = 3; let width = 7; let x = 2.5;
    println!("{name} has {n} items");
    println!("[{name:>width$}] [{x:.2}] [{n:#06x}]");
    println!("{0} {1} {0} {name}", "a", "b");
    let s = format!("{n:?}-{name:?}");
    println!("{s} {}", s.len());
    println!("{{}} {{{n}}}");
    let v = vec![1, 2];
    println!("{v:?} {v:#?}");
    eprintln!("err {name}");
    print!("no newline ");
    println!();
    let mut out = String::new();
    use std::fmt::Write;
    write!(out, "{}-{}", 1, 2).unwrap();
    writeln!(out, "!").unwrap();
    print!("{out}");
}
