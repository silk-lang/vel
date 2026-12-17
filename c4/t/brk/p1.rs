fn main() {
    let mut out = vec![];
    for i in 0..3 {
        let c = |n: i32| { let mut k = 0; loop { k += 1; if k > n { break k * 10; } } };
        out.push(c(i));
        let d = || { for j in 0..5 { if j == 2 { continue; } if j == 4 { break; } out.len(); } 7 };
        if i == 1 { continue; }
        let x = d();
        out.push(x);
    }
    'outer: for a in 0..3 { for b in 0..3 { if b == 2 { continue 'outer; } if a == 2 { break 'outer; } } }
    let v = 'blk: { if out.len() > 2 { break 'blk 1; } 2 };
    println!("{:?} {}", out, v);
}
