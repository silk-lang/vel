// Assignment in loops: locals, through &mut, Option slots, Vec push/assign.
struct E(u32);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Z;
impl Drop for Z { fn drop(&mut self) { println!("drop Z"); } }
fn update(slot: &mut Option<E>, n: u32) { *slot = if n % 2 == 0 { Some(E(n)) } else { None }; }
fn main() {
    let mut cur = E(0);
    let mut i = 1;
    while i < 4 { cur = E(i); i += 1; }
    println!("while done {}", cur.0);
    let mut slot = None;
    for n in 0..5 { update(&mut slot, n); println!("n={}", n); }
    let mut zs = vec![Z, Z];
    for z in zs.iter_mut() { *z = Z; }
    println!("zs done");
    let mut grid = vec![vec![E(100), E(101)], vec![E(102)]];
    for row in grid.iter_mut() { for c in row.iter_mut() { *c = E(c.0 + 10); } }
    println!("grid done");
    let mut last: Option<Z> = None;
    loop { if last.is_some() { break; } last = Some(Z); }
    println!("loop done");
    let mut k = 0;
    let mut holder = E(500);
    'outer: loop {
        loop {
            holder = E(501 + k);
            k += 1;
            if k == 2 { break 'outer; }
            continue 'outer;
        }
    }
    println!("end {}", holder.0);
}
