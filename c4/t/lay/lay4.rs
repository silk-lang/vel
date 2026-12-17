#![allow(dead_code)]
macro_rules! off { ($s:expr, $($f:tt),*) => {{ let b = &$s as *const _ as usize; let mut v = Vec::new(); $( v.push(&$s.$f as *const _ as usize - b); )* v }} }
static ZB: u8 = 7;
trait D { fn d() -> Self; } impl<T: Default> D for T { fn d() -> T { T::default() } }
struct S0 { f0: i128, f1: (u16, u8, u8), f2: (u16, u8, u8), f3: Option<u64>, f4: &'static u8 }
enum E0 { V0([u32; 0], Option<&'static u8>, bool), V1 }
struct S1 { f0: (u8, u16), f1: [u8; 3], f2: u32, f3: i128, f4: [u32; 0] }
enum E1 { V0([u32; 0], Option<&'static u8>, [u32; 0]), V1(Option<&'static u8>), V2 }
struct S2 { f0: u16, f1: u16 }
enum E2 { V0, V1(Option<bool>, (u16, u8, u8), &'static u8) }
struct S3 { f0: Option<u64>, f1: Option<u8>, f2: [u32; 0] }
enum E3 { V0, V1, V2([u32; 0], [u16; 3], std::num::NonZeroU16) }
struct S4 { f0: [u16; 3], f1: Option<bool> }
enum E4 { V0, V1, V2 }
struct S5 { f0: u64, f1: (u8, u16), f2: Option<char>, f3: u32, f4: u8 }
enum E5 { V0(u16), V1(Option<char>, Option<char>, std::num::NonZeroU16) }
struct S6 { f0: &'static u8, f1: [u32; 0] }
enum E6 { V0(u32, (u8, u16)), V1(u8, std::num::NonZeroU16), V2 }
struct S7 { f0: Option<u8>, f1: u64, f2: u8 }
enum E7 { V0(bool, i128, char), V1(Option<u64>, char, [u8; 3]), V2([u32; 0], Option<char>, u64) }
struct S8 { f0: std::num::NonZeroU16, f1: char, f2: u8, f3: [u16; 3], f4: &'static u8 }
enum E8 { V0(bool), V1(Option<&'static u8>, [u32; 0], &'static u8) }
struct S9 { f0: u16, f1: [u8; 3] }
enum E9 { V0(u8, Option<&'static u8>), V1((u8, u16), Option<char>), V2 }
#[repr(C)] struct S10 { f0: u32, f1: char }
enum E10 { V0, V1((bool, u32), Option<&'static u8>) }
#[repr(packed)] struct S11 { f0: [u8; 3], f1: &'static u8, f2: (), f3: &'static u8, f4: [u8; 3] }
enum E11 { V0((u8, u16)), V1(Option<&'static u8>) }
#[repr(C)] struct S12 { f0: char, f1: bool, f2: [u32; 0] }
enum E12 { V0((), Option<&'static u8>, u32), V1(u16, u64, u64) }
struct S13 { f0: Option<u64>, f1: [u16; 3] }
enum E13 { V0(std::num::NonZeroU16, Option<&'static u8>), V1((u8, u16), Option<u64>, bool), V2 }
#[repr(C)] struct S14 { f0: Option<u8>, f1: (), f2: i128 }
enum E14 { V0(char, char), V1 }
#[repr(packed)] struct S15 { f0: [u16; 3], f1: std::num::NonZeroU16 }
enum E15 { V0, V1 }
#[repr(C)] struct S16 { f0: (u8, u16), f1: (bool, u32), f2: Option<u64> }
enum E16 { V0, V1([u8; 3], (u16, u8, u8)) }
struct S17 { f0: Option<u64>, f1: &'static u8, f2: [u8; 3], f3: &'static u8 }
enum E17 { V0((bool, u32), (u8, u16), u16), V1 }
struct S18 { f0: (), f1: u32 }
enum E18 { V0(u32), V1, V2(i128, (bool, u32), u16) }
#[repr(packed)] struct S19 { f0: Option<bool>, f1: (bool, u32), f2: u32 }
enum E19 { V0(u8, (), &'static u8), V1 }
struct S20 { f0: Option<char>, f1: &'static u8, f2: u8, f3: Option<&'static u8>, f4: u32 }
enum E20 { V0, V1(std::num::NonZeroU16, Option<bool>) }
struct S21 { f0: &'static u8, f1: (u16, u8, u8), f2: (u16, u8, u8), f3: (u16, u8, u8), f4: i128 }
enum E21 { V0(Option<&'static u8>, u32), V1(u8, Option<u8>, u64) }
struct S22 { f0: Option<&'static u8>, f1: (), f2: [u16; 3], f3: u8, f4: (bool, u32) }
enum E22 { V0(Option<u64>), V1(Option<bool>) }
struct S23 { f0: (), f1: Option<u8>, f2: Option<bool>, f3: Option<char>, f4: [u16; 3] }
enum E23 { V0(char), V1(Option<u8>, &'static u8, Option<bool>), V2([u8; 3]) }
struct S24 { f0: (), f1: (bool, u32), f2: u16 }
enum E24 { V0(u64), V1((), [u16; 3], char), V2(Option<char>, [u32; 0], Option<u64>) }
struct S25 { f0: Option<bool>, f1: Option<&'static u8>, f2: (u16, u8, u8), f3: Option<bool>, f4: u32 }
enum E25 { V0, V1(&'static u8, (bool, u32)), V2([u32; 0], &'static u8) }
#[repr(packed)] struct S26 { f0: [u32; 0], f1: [u8; 3] }
enum E26 { V0(u8), V1(Option<u8>, [u8; 3]), V2 }
#[repr(C)] struct S27 { f0: (u16, u8, u8), f1: u64 }
enum E27 { V0, V1(char), V2([u16; 3], bool, u8) }
struct S28 { f0: i128, f1: u16, f2: bool, f3: Option<u8>, f4: [u16; 3] }
enum E28 { V0(Option<u8>, u32, std::num::NonZeroU16), V1([u8; 3], (u16, u8, u8), (u16, u8, u8)) }
#[repr(C)] struct S29 { f0: [u32; 0], f1: u8, f2: Option<char> }
enum E29 { V0(Option<bool>, [u32; 0], char), V1, V2 }
struct S30 { f0: Option<u8>, f1: Option<char>, f2: u32 }
enum E30 { V0(u8, (bool, u32)), V1, V2 }
struct S31 { f0: Option<bool>, f1: i128, f2: std::num::NonZeroU16, f3: [u16; 3], f4: () }
enum E31 { V0, V1(u16, bool, i128) }
#[repr(C)] struct S32 { f0: [u8; 3], f1: (), f2: [u8; 3], f3: Option<u64> }
enum E32 { V0(&'static u8, u32, Option<u8>), V1(Option<u64>, i128, (u8, u16)), V2(Option<u64>) }
struct S33 { f0: (u8, u16), f1: Option<char>, f2: Option<&'static u8>, f3: char }
enum E33 { V0(&'static u8, ()), V1(std::num::NonZeroU16) }
#[repr(C)] struct S34 { f0: Option<u64>, f1: u8 }
enum E34 { V0, V1, V2(i128, &'static u8, u64) }
#[repr(packed)] struct S35 { f0: u32, f1: bool, f2: u32, f3: i128, f4: (u16, u8, u8) }
enum E35 { V0(Option<u8>, ()), V1([u8; 3], Option<bool>, std::num::NonZeroU16), V2(Option<u64>, Option<bool>, u64) }
struct S36 { f0: std::num::NonZeroU16, f1: Option<&'static u8>, f2: u8 }
enum E36 { V0, V1 }
struct S37 { f0: [u8; 3], f1: Option<u8>, f2: u8 }
enum E37 { V0(Option<u8>, Option<&'static u8>), V1(u64, (), &'static u8), V2 }
#[repr(packed)] struct S38 { f0: char, f1: Option<u64>, f2: std::num::NonZeroU16, f3: u8 }
enum E38 { V0(i128), V1([u32; 0]), V2(Option<u64>) }
struct S39 { f0: i128, f1: Option<&'static u8>, f2: &'static u8 }
enum E39 { V0(bool, Option<bool>), V1(char, char) }
struct S40 { f0: u64, f1: [u8; 3], f2: Option<u8> }
enum E40 { V0(Option<char>, u64), V1(std::num::NonZeroU16, i128, [u8; 3]) }
struct S41 { f0: Option<char>, f1: [u32; 0], f2: u8 }
enum E41 { V0((bool, u32), u64), V1(Option<u64>, char) }
struct S42 { f0: (), f1: u64 }
enum E42 { V0([u8; 3], char, bool), V1 }
struct S43 { f0: bool, f1: bool, f2: (u8, u16) }
enum E43 { V0((u16, u8, u8)), V1 }
#[repr(packed)] struct S44 { f0: Option<bool>, f1: Option<char> }
enum E44 { V0(std::num::NonZeroU16, char), V1(u8, [u32; 0]), V2 }
struct S45 { f0: bool, f1: std::num::NonZeroU16, f2: (u16, u8, u8) }
enum E45 { V0(char, Option<&'static u8>, bool), V1, V2 }
#[repr(C)] struct S46 { f0: u32, f1: [u32; 0], f2: Option<char>, f3: &'static u8 }
enum E46 { V0([u16; 3], [u16; 3]), V1 }
#[repr(C)] struct S47 { f0: Option<char>, f1: [u8; 3], f2: Option<bool> }
enum E47 { V0(bool, Option<char>, char), V1(u32), V2((u8, u16), ()) }
#[repr(C)] struct S48 { f0: u8, f1: (bool, u32) }
enum E48 { V0([u16; 3]), V1(Option<bool>, char) }
#[repr(C)] struct S49 { f0: &'static u8, f1: bool, f2: i128, f3: u32, f4: Option<char> }
enum E49 { V0(u64), V1(&'static u8, u8, u64), V2 }
#[repr(C)] struct S50 { f0: [u16; 3], f1: (u16, u8, u8), f2: Option<char> }
enum E50 { V0([u32; 0]), V1(u8, u64, [u16; 3]) }
#[repr(C)] struct S51 { f0: [u16; 3], f1: Option<bool>, f2: i128, f3: i128 }
enum E51 { V0, V1([u32; 0], u32, i128), V2 }
#[repr(C)] struct S52 { f0: bool, f1: Option<char>, f2: (), f3: bool, f4: () }
enum E52 { V0((), std::num::NonZeroU16, (u8, u16)), V1(Option<&'static u8>, (u8, u16), (bool, u32)) }
struct S53 { f0: (), f1: [u32; 0], f2: [u16; 3], f3: i128 }
enum E53 { V0, V1, V2(&'static u8) }
#[repr(packed)] struct S54 { f0: [u32; 0], f1: bool }
enum E54 { V0, V1(Option<char>, u16), V2(u32, Option<u8>) }
struct S55 { f0: (), f1: [u16; 3], f2: Option<u8>, f3: u16, f4: Option<u64> }
enum E55 { V0(Option<u8>), V1, V2 }
#[repr(C)] struct S56 { f0: (u16, u8, u8), f1: u64, f2: char, f3: u16, f4: (bool, u32) }
enum E56 { V0, V1((u16, u8, u8), [u8; 3]) }
#[repr(packed)] struct S57 { f0: (u16, u8, u8), f1: Option<&'static u8>, f2: [u16; 3], f3: [u32; 0], f4: &'static u8 }
enum E57 { V0((u8, u16)), V1(Option<u8>), V2(u64, Option<u64>, (u8, u16)) }
#[repr(C)] struct S58 { f0: [u16; 3], f1: [u16; 3], f2: Option<&'static u8>, f3: &'static u8 }
enum E58 { V0(Option<u8>, char), V1(Option<u64>) }
struct S59 { f0: u16, f1: [u32; 0], f2: u16 }
enum E59 { V0(std::num::NonZeroU16, u8), V1, V2 }
struct S60 { f0: i128, f1: [u16; 3], f2: u32 }
enum E60 { V0([u32; 0]), V1((), ()) }
struct S61 { f0: char, f1: Option<bool>, f2: Option<bool>, f3: () }
enum E61 { V0, V1(Option<&'static u8>, char, (u16, u8, u8)) }
#[repr(C)] struct S62 { f0: [u16; 3], f1: Option<char>, f2: [u8; 3], f3: (bool, u32), f4: [u8; 3] }
enum E62 { V0(i128, bool), V1([u32; 0], (bool, u32), &'static u8), V2 }
#[repr(C)] struct S63 { f0: Option<bool>, f1: u32, f2: i128, f3: u32, f4: std::num::NonZeroU16 }
enum E63 { V0((u8, u16), u8, u32), V1(char, Option<&'static u8>), V2 }
struct S64 { f0: (), f1: Option<bool>, f2: (u8, u16), f3: [u8; 3] }
enum E64 { V0((bool, u32), u64), V1((u16, u8, u8), &'static u8), V2((u16, u8, u8), Option<u64>) }
#[repr(C)] struct S65 { f0: (u16, u8, u8), f1: Option<bool>, f2: Option<u8>, f3: Option<char> }
enum E65 { V0, V1((bool, u32), u8) }
#[repr(C)] struct S66 { f0: Option<char>, f1: &'static u8, f2: Option<char>, f3: char }
enum E66 { V0(i128, [u8; 3], &'static u8), V1(bool), V2 }
#[repr(C)] struct S67 { f0: (u8, u16), f1: u8, f2: Option<u8>, f3: Option<u64>, f4: u16 }
enum E67 { V0(u8, [u32; 0]), V1(u32, &'static u8, i128) }
struct S68 { f0: i128, f1: u32, f2: Option<bool>, f3: u32 }
enum E68 { V0(u32, u8), V1(u64) }
#[repr(packed)] struct S69 { f0: Option<u8>, f1: Option<u8>, f2: (), f3: Option<u64>, f4: Option<bool> }
enum E69 { V0(Option<bool>, Option<bool>), V1(()), V2(i128, u32, Option<&'static u8>) }
struct S70 { f0: std::num::NonZeroU16, f1: (bool, u32) }
enum E70 { V0, V1(i128, [u32; 0], u8), V2(u8, u64) }
#[repr(packed)] struct S71 { f0: std::num::NonZeroU16, f1: [u8; 3], f2: Option<u8>, f3: bool, f4: [u32; 0] }
enum E71 { V0(char, Option<char>), V1(Option<u64>, (u8, u16), [u16; 3]) }
struct S72 { f0: (), f1: (u8, u16) }
enum E72 { V0(bool), V1, V2(u8, &'static u8, ()) }
struct S73 { f0: Option<bool>, f1: u64 }
enum E73 { V0(char, &'static u8), V1(Option<&'static u8>) }
struct S74 { f0: Option<&'static u8>, f1: Option<u64>, f2: Option<u8>, f3: (u16, u8, u8), f4: bool }
enum E74 { V0((u8, u16)), V1([u16; 3], (), Option<char>), V2(i128, u32) }
#[repr(packed)] struct S75 { f0: Option<u8>, f1: Option<char>, f2: u16, f3: char, f4: [u8; 3] }
enum E75 { V0, V1(u8), V2((bool, u32), (u16, u8, u8), Option<u8>) }
struct S76 { f0: Option<&'static u8>, f1: bool, f2: std::num::NonZeroU16, f3: bool, f4: Option<bool> }
enum E76 { V0([u32; 0]), V1(Option<u64>, i128), V2 }
struct S77 { f0: &'static u8, f1: bool, f2: u8 }
enum E77 { V0(u32), V1([u16; 3], Option<&'static u8>) }
struct S78 { f0: (), f1: (u16, u8, u8) }
enum E78 { V0, V1(std::num::NonZeroU16), V2(u32) }
#[repr(packed)] struct S79 { f0: char, f1: u16, f2: i128, f3: std::num::NonZeroU16, f4: Option<u64> }
enum E79 { V0(Option<bool>, (u8, u16)), V1(u32, i128, (u8, u16)) }
#[repr(packed)] struct S80 { f0: u32, f1: (bool, u32), f2: u32, f3: [u8; 3], f4: u64 }
enum E80 { V0, V1(u8, Option<char>, ()), V2((u8, u16)) }
struct S81 { f0: (u16, u8, u8), f1: u8 }
enum E81 { V0([u32; 0], Option<char>), V1(Option<bool>, Option<char>) }
struct S82 { f0: [u16; 3], f1: char }
enum E82 { V0, V1((u8, u16), [u16; 3]), V2([u32; 0], Option<bool>, (u16, u8, u8)) }
struct S83 { f0: u32, f1: u64, f2: [u8; 3], f3: Option<&'static u8>, f4: u64 }
enum E83 { V0(char), V1(u16, (u16, u8, u8), &'static u8) }
struct S84 { f0: u64, f1: Option<u8> }
enum E84 { V0, V1(std::num::NonZeroU16, u32, Option<bool>) }
#[repr(packed)] struct S85 { f0: Option<u64>, f1: [u8; 3], f2: [u32; 0], f3: char, f4: [u8; 3] }
enum E85 { V0(std::num::NonZeroU16, Option<&'static u8>), V1, V2(Option<&'static u8>, Option<bool>, Option<u8>) }
struct S86 { f0: [u16; 3], f1: Option<bool> }
enum E86 { V0([u32; 0], (u16, u8, u8)), V1, V2(char, Option<u64>, Option<bool>) }
#[repr(C)] struct S87 { f0: u64, f1: Option<&'static u8>, f2: bool, f3: [u16; 3] }
enum E87 { V0((bool, u32)), V1(&'static u8), V2(Option<u64>) }
struct S88 { f0: &'static u8, f1: u8, f2: [u32; 0] }
enum E88 { V0(Option<u8>), V1(&'static u8, std::num::NonZeroU16, Option<bool>) }
struct S89 { f0: u32, f1: (bool, u32), f2: [u16; 3], f3: (u16, u8, u8) }
enum E89 { V0(Option<u8>), V1, V2(bool, Option<bool>) }
struct S90 { f0: u64, f1: u8, f2: (u8, u16) }
enum E90 { V0(bool, bool), V1 }
#[repr(packed)] struct S91 { f0: u16, f1: Option<char>, f2: bool, f3: [u8; 3], f4: (u8, u16) }
enum E91 { V0(char), V1((u16, u8, u8), u16, [u8; 3]) }
#[repr(C)] struct S92 { f0: u64, f1: &'static u8, f2: Option<char>, f3: bool, f4: Option<bool> }
enum E92 { V0(Option<u8>, &'static u8), V1(u16, [u32; 0]) }
#[repr(packed)] struct S93 { f0: [u8; 3], f1: Option<char> }
enum E93 { V0((bool, u32), std::num::NonZeroU16, Option<&'static u8>), V1((u8, u16), (), (u16, u8, u8)) }
struct S94 { f0: std::num::NonZeroU16, f1: u64, f2: &'static u8, f3: u64, f4: Option<u64> }
enum E94 { V0(u8, Option<bool>, u16), V1(Option<&'static u8>, std::num::NonZeroU16), V2(Option<&'static u8>, Option<bool>, (u8, u16)) }
#[repr(packed)] struct S95 { f0: Option<u8>, f1: u64 }
enum E95 { V0(u16, (), u64), V1(i128) }
#[repr(C)] struct S96 { f0: Option<char>, f1: Option<u8>, f2: u32, f3: (bool, u32) }
enum E96 { V0(Option<u8>), V1(&'static u8, u64, u32), V2 }
#[repr(packed)] struct S97 { f0: u64, f1: i128, f2: &'static u8 }
enum E97 { V0(Option<u8>, (u8, u16)), V1 }
#[repr(C)] struct S98 { f0: bool, f1: u32, f2: (u16, u8, u8), f3: (u16, u8, u8) }
enum E98 { V0((bool, u32)), V1(u16), V2(u8, (u16, u8, u8)) }
#[repr(packed)] struct S99 { f0: (u8, u16), f1: Option<bool>, f2: (), f3: [u8; 3] }
enum E99 { V0((u8, u16)), V1 }
struct S100 { f0: Option<bool>, f1: (bool, u32), f2: () }
enum E100 { V0(i128), V1(char) }
struct S101 { f0: [u32; 0], f1: u64 }
enum E101 { V0(std::num::NonZeroU16, [u8; 3]), V1((u16, u8, u8), std::num::NonZeroU16), V2 }
struct S102 { f0: Option<u8>, f1: (u8, u16), f2: u64 }
enum E102 { V0(Option<u8>), V1([u16; 3], (bool, u32)), V2 }
struct S103 { f0: (u8, u16), f1: bool, f2: Option<u8> }
enum E103 { V0, V1(u32, (u16, u8, u8), Option<u64>) }
struct S104 { f0: Option<u64>, f1: u16 }
enum E104 { V0(std::num::NonZeroU16, &'static u8), V1, V2((u8, u16)) }
#[repr(C)] struct S105 { f0: Option<u8>, f1: bool, f2: [u16; 3] }
enum E105 { V0([u8; 3]), V1 }
struct S106 { f0: &'static u8, f1: Option<char>, f2: u8, f3: (), f4: u16 }
enum E106 { V0(Option<bool>, ()), V1 }
struct S107 { f0: Option<u64>, f1: [u32; 0], f2: Option<u64>, f3: i128 }
enum E107 { V0, V1(Option<u8>, (u16, u8, u8), i128) }
struct S108 { f0: Option<u8>, f1: [u16; 3], f2: (), f3: i128 }
enum E108 { V0(u16, char), V1, V2(bool, Option<bool>, [u8; 3]) }
#[repr(packed)] struct S109 { f0: Option<&'static u8>, f1: () }
enum E109 { V0(u8, u32), V1, V2(&'static u8) }
struct S110 { f0: Option<&'static u8>, f1: [u8; 3], f2: u16 }
enum E110 { V0, V1(Option<&'static u8>, Option<u64>), V2(&'static u8, ()) }
struct S111 { f0: [u32; 0], f1: Option<u64> }
enum E111 { V0(Option<u8>, bool), V1(Option<&'static u8>, (u16, u8, u8), u16), V2(std::num::NonZeroU16, (u16, u8, u8)) }
#[repr(C)] struct S112 { f0: char, f1: u16, f2: [u8; 3], f3: () }
enum E112 { V0((u16, u8, u8)), V1 }
#[repr(C)] struct S113 { f0: Option<u8>, f1: std::num::NonZeroU16 }
enum E113 { V0, V1(i128, (u8, u16), ()) }
struct S114 { f0: u32, f1: u16, f2: Option<&'static u8>, f3: Option<u8>, f4: (u8, u16) }
enum E114 { V0(std::num::NonZeroU16), V1(u32, Option<u8>, (bool, u32)) }
struct S115 { f0: Option<bool>, f1: Option<&'static u8>, f2: char, f3: u16 }
enum E115 { V0, V1(&'static u8, &'static u8), V2((u16, u8, u8)) }
#[repr(packed)] struct S116 { f0: char, f1: Option<char>, f2: Option<char>, f3: u16, f4: char }
enum E116 { V0(bool), V1(()), V2(Option<char>) }
#[repr(packed)] struct S117 { f0: Option<&'static u8>, f1: (u16, u8, u8), f2: (u8, u16) }
enum E117 { V0([u32; 0], bool, ()), V1(i128), V2(std::num::NonZeroU16, u32, u16) }
#[repr(C)] struct S118 { f0: (bool, u32), f1: [u16; 3], f2: Option<&'static u8>, f3: u8 }
enum E118 { V0(Option<u64>, Option<char>), V1([u16; 3]) }
struct S119 { f0: (bool, u32), f1: u16 }
enum E119 { V0(Option<u8>), V1, V2 }
fn main() {
  let s = S0 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: &ZB }; println!("S0 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S0>(), std::mem::size_of::<Option<S0>>());
  let e = E0::V0(Default::default(), Some(&ZB), Default::default()); let b = &e as *const _ as usize; if let E0::V0(x0, x1, x2) = &e { println!("E0 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E0>(), std::mem::size_of::<Option<E0>>()); }
  let s = S1 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S1 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S1>(), std::mem::size_of::<Option<S1>>());
  let e = E1::V0(Default::default(), Some(&ZB), Default::default()); let b = &e as *const _ as usize; if let E1::V0(x0, x1, x2) = &e { println!("E1 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E1>(), std::mem::size_of::<Option<E1>>()); }
  let s = S2 { f0: Default::default(), f1: Default::default() }; println!("S2 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S2>(), std::mem::size_of::<Option<S2>>());
  let e = E2::V1(Default::default(), Default::default(), &ZB); let b = &e as *const _ as usize; if let E2::V1(x0, x1, x2) = &e { println!("E2 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E2>(), std::mem::size_of::<Option<E2>>()); }
  let s = S3 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S3 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S3>(), std::mem::size_of::<Option<S3>>());
  let e = E3::V2(Default::default(), Default::default(), std::num::NonZeroU16::new(3).unwrap()); let b = &e as *const _ as usize; if let E3::V2(x0, x1, x2) = &e { println!("E3 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E3>(), std::mem::size_of::<Option<E3>>()); }
  let s = S4 { f0: Default::default(), f1: Default::default() }; println!("S4 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S4>(), std::mem::size_of::<Option<S4>>());
  println!("E4 {}", std::mem::size_of::<E4>());
  let s = S5 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S5 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S5>(), std::mem::size_of::<Option<S5>>());
  let e = E5::V1(Default::default(), Default::default(), std::num::NonZeroU16::new(3).unwrap()); let b = &e as *const _ as usize; if let E5::V1(x0, x1, x2) = &e { println!("E5 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E5>(), std::mem::size_of::<Option<E5>>()); }
  let s = S6 { f0: &ZB, f1: Default::default() }; println!("S6 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S6>(), std::mem::size_of::<Option<S6>>());
  let e = E6::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E6::V0(x0, x1) = &e { println!("E6 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E6>(), std::mem::size_of::<Option<E6>>()); }
  let s = S7 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S7 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S7>(), std::mem::size_of::<Option<S7>>());
  let e = E7::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E7::V0(x0, x1, x2) = &e { println!("E7 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E7>(), std::mem::size_of::<Option<E7>>()); }
  let s = S8 { f0: std::num::NonZeroU16::new(3).unwrap(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: &ZB }; println!("S8 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S8>(), std::mem::size_of::<Option<S8>>());
  let e = E8::V1(Some(&ZB), Default::default(), &ZB); let b = &e as *const _ as usize; if let E8::V1(x0, x1, x2) = &e { println!("E8 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E8>(), std::mem::size_of::<Option<E8>>()); }
  let s = S9 { f0: Default::default(), f1: Default::default() }; println!("S9 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S9>(), std::mem::size_of::<Option<S9>>());
  let e = E9::V0(Default::default(), Some(&ZB)); let b = &e as *const _ as usize; if let E9::V0(x0, x1) = &e { println!("E9 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E9>(), std::mem::size_of::<Option<E9>>()); }
  let s = S10 { f0: Default::default(), f1: Default::default() }; println!("S10 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S10>(), std::mem::size_of::<Option<S10>>());
  let e = E10::V1(Default::default(), Some(&ZB)); let b = &e as *const _ as usize; if let E10::V1(x0, x1) = &e { println!("E10 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E10>(), std::mem::size_of::<Option<E10>>()); }
  println!("S11 {} {}", std::mem::size_of::<S11>(), std::mem::align_of::<S11>());
  let e = E11::V0(Default::default()); let b = &e as *const _ as usize; if let E11::V0(x0) = &e { println!("E11 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E11>(), std::mem::size_of::<Option<E11>>()); }
  let s = S12 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S12 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S12>(), std::mem::size_of::<Option<S12>>());
  let e = E12::V0(Default::default(), Some(&ZB), Default::default()); let b = &e as *const _ as usize; if let E12::V0(x0, x1, x2) = &e { println!("E12 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E12>(), std::mem::size_of::<Option<E12>>()); }
  let s = S13 { f0: Default::default(), f1: Default::default() }; println!("S13 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S13>(), std::mem::size_of::<Option<S13>>());
  let e = E13::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E13::V1(x0, x1, x2) = &e { println!("E13 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E13>(), std::mem::size_of::<Option<E13>>()); }
  let s = S14 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S14 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S14>(), std::mem::size_of::<Option<S14>>());
  let e = E14::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E14::V0(x0, x1) = &e { println!("E14 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E14>(), std::mem::size_of::<Option<E14>>()); }
  println!("S15 {} {}", std::mem::size_of::<S15>(), std::mem::align_of::<S15>());
  println!("E15 {}", std::mem::size_of::<E15>());
  let s = S16 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S16 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S16>(), std::mem::size_of::<Option<S16>>());
  let e = E16::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E16::V1(x0, x1) = &e { println!("E16 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E16>(), std::mem::size_of::<Option<E16>>()); }
  let s = S17 { f0: Default::default(), f1: &ZB, f2: Default::default(), f3: &ZB }; println!("S17 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S17>(), std::mem::size_of::<Option<S17>>());
  let e = E17::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E17::V0(x0, x1, x2) = &e { println!("E17 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E17>(), std::mem::size_of::<Option<E17>>()); }
  let s = S18 { f0: Default::default(), f1: Default::default() }; println!("S18 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S18>(), std::mem::size_of::<Option<S18>>());
  let e = E18::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E18::V2(x0, x1, x2) = &e { println!("E18 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E18>(), std::mem::size_of::<Option<E18>>()); }
  println!("S19 {} {}", std::mem::size_of::<S19>(), std::mem::align_of::<S19>());
  let e = E19::V0(Default::default(), Default::default(), &ZB); let b = &e as *const _ as usize; if let E19::V0(x0, x1, x2) = &e { println!("E19 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E19>(), std::mem::size_of::<Option<E19>>()); }
  let s = S20 { f0: Default::default(), f1: &ZB, f2: Default::default(), f3: Some(&ZB), f4: Default::default() }; println!("S20 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S20>(), std::mem::size_of::<Option<S20>>());
  let e = E20::V1(std::num::NonZeroU16::new(3).unwrap(), Default::default()); let b = &e as *const _ as usize; if let E20::V1(x0, x1) = &e { println!("E20 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E20>(), std::mem::size_of::<Option<E20>>()); }
  let s = S21 { f0: &ZB, f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S21 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S21>(), std::mem::size_of::<Option<S21>>());
  let e = E21::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E21::V1(x0, x1, x2) = &e { println!("E21 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E21>(), std::mem::size_of::<Option<E21>>()); }
  let s = S22 { f0: Some(&ZB), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S22 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S22>(), std::mem::size_of::<Option<S22>>());
  let e = E22::V0(Default::default()); let b = &e as *const _ as usize; if let E22::V0(x0) = &e { println!("E22 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E22>(), std::mem::size_of::<Option<E22>>()); }
  let s = S23 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S23 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S23>(), std::mem::size_of::<Option<S23>>());
  let e = E23::V1(Default::default(), &ZB, Default::default()); let b = &e as *const _ as usize; if let E23::V1(x0, x1, x2) = &e { println!("E23 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E23>(), std::mem::size_of::<Option<E23>>()); }
  let s = S24 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S24 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S24>(), std::mem::size_of::<Option<S24>>());
  let e = E24::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E24::V1(x0, x1, x2) = &e { println!("E24 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E24>(), std::mem::size_of::<Option<E24>>()); }
  let s = S25 { f0: Default::default(), f1: Some(&ZB), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S25 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S25>(), std::mem::size_of::<Option<S25>>());
  let e = E25::V1(&ZB, Default::default()); let b = &e as *const _ as usize; if let E25::V1(x0, x1) = &e { println!("E25 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E25>(), std::mem::size_of::<Option<E25>>()); }
  println!("S26 {} {}", std::mem::size_of::<S26>(), std::mem::align_of::<S26>());
  let e = E26::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E26::V1(x0, x1) = &e { println!("E26 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E26>(), std::mem::size_of::<Option<E26>>()); }
  let s = S27 { f0: Default::default(), f1: Default::default() }; println!("S27 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S27>(), std::mem::size_of::<Option<S27>>());
  let e = E27::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E27::V2(x0, x1, x2) = &e { println!("E27 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E27>(), std::mem::size_of::<Option<E27>>()); }
  let s = S28 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S28 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S28>(), std::mem::size_of::<Option<S28>>());
  let e = E28::V0(Default::default(), Default::default(), std::num::NonZeroU16::new(3).unwrap()); let b = &e as *const _ as usize; if let E28::V0(x0, x1, x2) = &e { println!("E28 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E28>(), std::mem::size_of::<Option<E28>>()); }
  let s = S29 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S29 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S29>(), std::mem::size_of::<Option<S29>>());
  let e = E29::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E29::V0(x0, x1, x2) = &e { println!("E29 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E29>(), std::mem::size_of::<Option<E29>>()); }
  let s = S30 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S30 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S30>(), std::mem::size_of::<Option<S30>>());
  let e = E30::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E30::V0(x0, x1) = &e { println!("E30 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E30>(), std::mem::size_of::<Option<E30>>()); }
  let s = S31 { f0: Default::default(), f1: Default::default(), f2: std::num::NonZeroU16::new(3).unwrap(), f3: Default::default(), f4: Default::default() }; println!("S31 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S31>(), std::mem::size_of::<Option<S31>>());
  let e = E31::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E31::V1(x0, x1, x2) = &e { println!("E31 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E31>(), std::mem::size_of::<Option<E31>>()); }
  let s = S32 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S32 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S32>(), std::mem::size_of::<Option<S32>>());
  let e = E32::V0(&ZB, Default::default(), Default::default()); let b = &e as *const _ as usize; if let E32::V0(x0, x1, x2) = &e { println!("E32 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E32>(), std::mem::size_of::<Option<E32>>()); }
  let s = S33 { f0: Default::default(), f1: Default::default(), f2: Some(&ZB), f3: Default::default() }; println!("S33 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S33>(), std::mem::size_of::<Option<S33>>());
  let e = E33::V0(&ZB, Default::default()); let b = &e as *const _ as usize; if let E33::V0(x0, x1) = &e { println!("E33 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E33>(), std::mem::size_of::<Option<E33>>()); }
  let s = S34 { f0: Default::default(), f1: Default::default() }; println!("S34 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S34>(), std::mem::size_of::<Option<S34>>());
  let e = E34::V2(Default::default(), &ZB, Default::default()); let b = &e as *const _ as usize; if let E34::V2(x0, x1, x2) = &e { println!("E34 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E34>(), std::mem::size_of::<Option<E34>>()); }
  println!("S35 {} {}", std::mem::size_of::<S35>(), std::mem::align_of::<S35>());
  let e = E35::V1(Default::default(), Default::default(), std::num::NonZeroU16::new(3).unwrap()); let b = &e as *const _ as usize; if let E35::V1(x0, x1, x2) = &e { println!("E35 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E35>(), std::mem::size_of::<Option<E35>>()); }
  let s = S36 { f0: std::num::NonZeroU16::new(3).unwrap(), f1: Some(&ZB), f2: Default::default() }; println!("S36 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S36>(), std::mem::size_of::<Option<S36>>());
  println!("E36 {}", std::mem::size_of::<E36>());
  let s = S37 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S37 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S37>(), std::mem::size_of::<Option<S37>>());
  let e = E37::V1(Default::default(), Default::default(), &ZB); let b = &e as *const _ as usize; if let E37::V1(x0, x1, x2) = &e { println!("E37 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E37>(), std::mem::size_of::<Option<E37>>()); }
  println!("S38 {} {}", std::mem::size_of::<S38>(), std::mem::align_of::<S38>());
  let e = E38::V0(Default::default()); let b = &e as *const _ as usize; if let E38::V0(x0) = &e { println!("E38 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E38>(), std::mem::size_of::<Option<E38>>()); }
  let s = S39 { f0: Default::default(), f1: Some(&ZB), f2: &ZB }; println!("S39 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S39>(), std::mem::size_of::<Option<S39>>());
  let e = E39::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E39::V0(x0, x1) = &e { println!("E39 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E39>(), std::mem::size_of::<Option<E39>>()); }
  let s = S40 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S40 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S40>(), std::mem::size_of::<Option<S40>>());
  let e = E40::V1(std::num::NonZeroU16::new(3).unwrap(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E40::V1(x0, x1, x2) = &e { println!("E40 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E40>(), std::mem::size_of::<Option<E40>>()); }
  let s = S41 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S41 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S41>(), std::mem::size_of::<Option<S41>>());
  let e = E41::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E41::V0(x0, x1) = &e { println!("E41 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E41>(), std::mem::size_of::<Option<E41>>()); }
  let s = S42 { f0: Default::default(), f1: Default::default() }; println!("S42 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S42>(), std::mem::size_of::<Option<S42>>());
  let e = E42::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E42::V0(x0, x1, x2) = &e { println!("E42 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E42>(), std::mem::size_of::<Option<E42>>()); }
  let s = S43 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S43 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S43>(), std::mem::size_of::<Option<S43>>());
  let e = E43::V0(Default::default()); let b = &e as *const _ as usize; if let E43::V0(x0) = &e { println!("E43 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E43>(), std::mem::size_of::<Option<E43>>()); }
  println!("S44 {} {}", std::mem::size_of::<S44>(), std::mem::align_of::<S44>());
  let e = E44::V0(std::num::NonZeroU16::new(3).unwrap(), Default::default()); let b = &e as *const _ as usize; if let E44::V0(x0, x1) = &e { println!("E44 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E44>(), std::mem::size_of::<Option<E44>>()); }
  let s = S45 { f0: Default::default(), f1: std::num::NonZeroU16::new(3).unwrap(), f2: Default::default() }; println!("S45 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S45>(), std::mem::size_of::<Option<S45>>());
  let e = E45::V0(Default::default(), Some(&ZB), Default::default()); let b = &e as *const _ as usize; if let E45::V0(x0, x1, x2) = &e { println!("E45 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E45>(), std::mem::size_of::<Option<E45>>()); }
  let s = S46 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: &ZB }; println!("S46 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S46>(), std::mem::size_of::<Option<S46>>());
  let e = E46::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E46::V0(x0, x1) = &e { println!("E46 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E46>(), std::mem::size_of::<Option<E46>>()); }
  let s = S47 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S47 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S47>(), std::mem::size_of::<Option<S47>>());
  let e = E47::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E47::V0(x0, x1, x2) = &e { println!("E47 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E47>(), std::mem::size_of::<Option<E47>>()); }
  let s = S48 { f0: Default::default(), f1: Default::default() }; println!("S48 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S48>(), std::mem::size_of::<Option<S48>>());
  let e = E48::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E48::V1(x0, x1) = &e { println!("E48 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E48>(), std::mem::size_of::<Option<E48>>()); }
  let s = S49 { f0: &ZB, f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S49 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S49>(), std::mem::size_of::<Option<S49>>());
  let e = E49::V1(&ZB, Default::default(), Default::default()); let b = &e as *const _ as usize; if let E49::V1(x0, x1, x2) = &e { println!("E49 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E49>(), std::mem::size_of::<Option<E49>>()); }
  let s = S50 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S50 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S50>(), std::mem::size_of::<Option<S50>>());
  let e = E50::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E50::V1(x0, x1, x2) = &e { println!("E50 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E50>(), std::mem::size_of::<Option<E50>>()); }
  let s = S51 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S51 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S51>(), std::mem::size_of::<Option<S51>>());
  let e = E51::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E51::V1(x0, x1, x2) = &e { println!("E51 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E51>(), std::mem::size_of::<Option<E51>>()); }
  let s = S52 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S52 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S52>(), std::mem::size_of::<Option<S52>>());
  let e = E52::V0(Default::default(), std::num::NonZeroU16::new(3).unwrap(), Default::default()); let b = &e as *const _ as usize; if let E52::V0(x0, x1, x2) = &e { println!("E52 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E52>(), std::mem::size_of::<Option<E52>>()); }
  let s = S53 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S53 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S53>(), std::mem::size_of::<Option<S53>>());
  let e = E53::V2(&ZB); let b = &e as *const _ as usize; if let E53::V2(x0) = &e { println!("E53 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E53>(), std::mem::size_of::<Option<E53>>()); }
  println!("S54 {} {}", std::mem::size_of::<S54>(), std::mem::align_of::<S54>());
  let e = E54::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E54::V1(x0, x1) = &e { println!("E54 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E54>(), std::mem::size_of::<Option<E54>>()); }
  let s = S55 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S55 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S55>(), std::mem::size_of::<Option<S55>>());
  let e = E55::V0(Default::default()); let b = &e as *const _ as usize; if let E55::V0(x0) = &e { println!("E55 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E55>(), std::mem::size_of::<Option<E55>>()); }
  let s = S56 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S56 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S56>(), std::mem::size_of::<Option<S56>>());
  let e = E56::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E56::V1(x0, x1) = &e { println!("E56 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E56>(), std::mem::size_of::<Option<E56>>()); }
  println!("S57 {} {}", std::mem::size_of::<S57>(), std::mem::align_of::<S57>());
  let e = E57::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E57::V2(x0, x1, x2) = &e { println!("E57 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E57>(), std::mem::size_of::<Option<E57>>()); }
  let s = S58 { f0: Default::default(), f1: Default::default(), f2: Some(&ZB), f3: &ZB }; println!("S58 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S58>(), std::mem::size_of::<Option<S58>>());
  let e = E58::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E58::V0(x0, x1) = &e { println!("E58 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E58>(), std::mem::size_of::<Option<E58>>()); }
  let s = S59 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S59 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S59>(), std::mem::size_of::<Option<S59>>());
  let e = E59::V0(std::num::NonZeroU16::new(3).unwrap(), Default::default()); let b = &e as *const _ as usize; if let E59::V0(x0, x1) = &e { println!("E59 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E59>(), std::mem::size_of::<Option<E59>>()); }
  let s = S60 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S60 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S60>(), std::mem::size_of::<Option<S60>>());
  let e = E60::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E60::V1(x0, x1) = &e { println!("E60 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E60>(), std::mem::size_of::<Option<E60>>()); }
  let s = S61 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S61 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S61>(), std::mem::size_of::<Option<S61>>());
  let e = E61::V1(Some(&ZB), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E61::V1(x0, x1, x2) = &e { println!("E61 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E61>(), std::mem::size_of::<Option<E61>>()); }
  let s = S62 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S62 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S62>(), std::mem::size_of::<Option<S62>>());
  let e = E62::V1(Default::default(), Default::default(), &ZB); let b = &e as *const _ as usize; if let E62::V1(x0, x1, x2) = &e { println!("E62 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E62>(), std::mem::size_of::<Option<E62>>()); }
  let s = S63 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: std::num::NonZeroU16::new(3).unwrap() }; println!("S63 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S63>(), std::mem::size_of::<Option<S63>>());
  let e = E63::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E63::V0(x0, x1, x2) = &e { println!("E63 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E63>(), std::mem::size_of::<Option<E63>>()); }
  let s = S64 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S64 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S64>(), std::mem::size_of::<Option<S64>>());
  let e = E64::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E64::V0(x0, x1) = &e { println!("E64 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E64>(), std::mem::size_of::<Option<E64>>()); }
  let s = S65 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S65 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S65>(), std::mem::size_of::<Option<S65>>());
  let e = E65::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E65::V1(x0, x1) = &e { println!("E65 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E65>(), std::mem::size_of::<Option<E65>>()); }
  let s = S66 { f0: Default::default(), f1: &ZB, f2: Default::default(), f3: Default::default() }; println!("S66 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S66>(), std::mem::size_of::<Option<S66>>());
  let e = E66::V0(Default::default(), Default::default(), &ZB); let b = &e as *const _ as usize; if let E66::V0(x0, x1, x2) = &e { println!("E66 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E66>(), std::mem::size_of::<Option<E66>>()); }
  let s = S67 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S67 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S67>(), std::mem::size_of::<Option<S67>>());
  let e = E67::V1(Default::default(), &ZB, Default::default()); let b = &e as *const _ as usize; if let E67::V1(x0, x1, x2) = &e { println!("E67 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E67>(), std::mem::size_of::<Option<E67>>()); }
  let s = S68 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S68 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S68>(), std::mem::size_of::<Option<S68>>());
  let e = E68::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E68::V0(x0, x1) = &e { println!("E68 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E68>(), std::mem::size_of::<Option<E68>>()); }
  println!("S69 {} {}", std::mem::size_of::<S69>(), std::mem::align_of::<S69>());
  let e = E69::V2(Default::default(), Default::default(), Some(&ZB)); let b = &e as *const _ as usize; if let E69::V2(x0, x1, x2) = &e { println!("E69 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E69>(), std::mem::size_of::<Option<E69>>()); }
  let s = S70 { f0: std::num::NonZeroU16::new(3).unwrap(), f1: Default::default() }; println!("S70 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S70>(), std::mem::size_of::<Option<S70>>());
  let e = E70::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E70::V1(x0, x1, x2) = &e { println!("E70 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E70>(), std::mem::size_of::<Option<E70>>()); }
  println!("S71 {} {}", std::mem::size_of::<S71>(), std::mem::align_of::<S71>());
  let e = E71::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E71::V1(x0, x1, x2) = &e { println!("E71 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E71>(), std::mem::size_of::<Option<E71>>()); }
  let s = S72 { f0: Default::default(), f1: Default::default() }; println!("S72 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S72>(), std::mem::size_of::<Option<S72>>());
  let e = E72::V2(Default::default(), &ZB, Default::default()); let b = &e as *const _ as usize; if let E72::V2(x0, x1, x2) = &e { println!("E72 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E72>(), std::mem::size_of::<Option<E72>>()); }
  let s = S73 { f0: Default::default(), f1: Default::default() }; println!("S73 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S73>(), std::mem::size_of::<Option<S73>>());
  let e = E73::V0(Default::default(), &ZB); let b = &e as *const _ as usize; if let E73::V0(x0, x1) = &e { println!("E73 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E73>(), std::mem::size_of::<Option<E73>>()); }
  let s = S74 { f0: Some(&ZB), f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S74 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S74>(), std::mem::size_of::<Option<S74>>());
  let e = E74::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E74::V1(x0, x1, x2) = &e { println!("E74 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E74>(), std::mem::size_of::<Option<E74>>()); }
  println!("S75 {} {}", std::mem::size_of::<S75>(), std::mem::align_of::<S75>());
  let e = E75::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E75::V2(x0, x1, x2) = &e { println!("E75 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E75>(), std::mem::size_of::<Option<E75>>()); }
  let s = S76 { f0: Some(&ZB), f1: Default::default(), f2: std::num::NonZeroU16::new(3).unwrap(), f3: Default::default(), f4: Default::default() }; println!("S76 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S76>(), std::mem::size_of::<Option<S76>>());
  let e = E76::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E76::V1(x0, x1) = &e { println!("E76 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E76>(), std::mem::size_of::<Option<E76>>()); }
  let s = S77 { f0: &ZB, f1: Default::default(), f2: Default::default() }; println!("S77 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S77>(), std::mem::size_of::<Option<S77>>());
  let e = E77::V1(Default::default(), Some(&ZB)); let b = &e as *const _ as usize; if let E77::V1(x0, x1) = &e { println!("E77 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E77>(), std::mem::size_of::<Option<E77>>()); }
  let s = S78 { f0: Default::default(), f1: Default::default() }; println!("S78 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S78>(), std::mem::size_of::<Option<S78>>());
  let e = E78::V1(std::num::NonZeroU16::new(3).unwrap()); let b = &e as *const _ as usize; if let E78::V1(x0) = &e { println!("E78 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E78>(), std::mem::size_of::<Option<E78>>()); }
  println!("S79 {} {}", std::mem::size_of::<S79>(), std::mem::align_of::<S79>());
  let e = E79::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E79::V1(x0, x1, x2) = &e { println!("E79 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E79>(), std::mem::size_of::<Option<E79>>()); }
  println!("S80 {} {}", std::mem::size_of::<S80>(), std::mem::align_of::<S80>());
  let e = E80::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E80::V1(x0, x1, x2) = &e { println!("E80 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E80>(), std::mem::size_of::<Option<E80>>()); }
  let s = S81 { f0: Default::default(), f1: Default::default() }; println!("S81 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S81>(), std::mem::size_of::<Option<S81>>());
  let e = E81::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E81::V0(x0, x1) = &e { println!("E81 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E81>(), std::mem::size_of::<Option<E81>>()); }
  let s = S82 { f0: Default::default(), f1: Default::default() }; println!("S82 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S82>(), std::mem::size_of::<Option<S82>>());
  let e = E82::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E82::V2(x0, x1, x2) = &e { println!("E82 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E82>(), std::mem::size_of::<Option<E82>>()); }
  let s = S83 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Some(&ZB), f4: Default::default() }; println!("S83 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S83>(), std::mem::size_of::<Option<S83>>());
  let e = E83::V1(Default::default(), Default::default(), &ZB); let b = &e as *const _ as usize; if let E83::V1(x0, x1, x2) = &e { println!("E83 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E83>(), std::mem::size_of::<Option<E83>>()); }
  let s = S84 { f0: Default::default(), f1: Default::default() }; println!("S84 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S84>(), std::mem::size_of::<Option<S84>>());
  let e = E84::V1(std::num::NonZeroU16::new(3).unwrap(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E84::V1(x0, x1, x2) = &e { println!("E84 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E84>(), std::mem::size_of::<Option<E84>>()); }
  println!("S85 {} {}", std::mem::size_of::<S85>(), std::mem::align_of::<S85>());
  let e = E85::V2(Some(&ZB), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E85::V2(x0, x1, x2) = &e { println!("E85 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E85>(), std::mem::size_of::<Option<E85>>()); }
  let s = S86 { f0: Default::default(), f1: Default::default() }; println!("S86 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S86>(), std::mem::size_of::<Option<S86>>());
  let e = E86::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E86::V2(x0, x1, x2) = &e { println!("E86 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E86>(), std::mem::size_of::<Option<E86>>()); }
  let s = S87 { f0: Default::default(), f1: Some(&ZB), f2: Default::default(), f3: Default::default() }; println!("S87 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S87>(), std::mem::size_of::<Option<S87>>());
  let e = E87::V0(Default::default()); let b = &e as *const _ as usize; if let E87::V0(x0) = &e { println!("E87 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E87>(), std::mem::size_of::<Option<E87>>()); }
  let s = S88 { f0: &ZB, f1: Default::default(), f2: Default::default() }; println!("S88 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S88>(), std::mem::size_of::<Option<S88>>());
  let e = E88::V1(&ZB, std::num::NonZeroU16::new(3).unwrap(), Default::default()); let b = &e as *const _ as usize; if let E88::V1(x0, x1, x2) = &e { println!("E88 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E88>(), std::mem::size_of::<Option<E88>>()); }
  let s = S89 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S89 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S89>(), std::mem::size_of::<Option<S89>>());
  let e = E89::V2(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E89::V2(x0, x1) = &e { println!("E89 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E89>(), std::mem::size_of::<Option<E89>>()); }
  let s = S90 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S90 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S90>(), std::mem::size_of::<Option<S90>>());
  let e = E90::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E90::V0(x0, x1) = &e { println!("E90 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E90>(), std::mem::size_of::<Option<E90>>()); }
  println!("S91 {} {}", std::mem::size_of::<S91>(), std::mem::align_of::<S91>());
  let e = E91::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E91::V1(x0, x1, x2) = &e { println!("E91 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E91>(), std::mem::size_of::<Option<E91>>()); }
  let s = S92 { f0: Default::default(), f1: &ZB, f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S92 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S92>(), std::mem::size_of::<Option<S92>>());
  let e = E92::V0(Default::default(), &ZB); let b = &e as *const _ as usize; if let E92::V0(x0, x1) = &e { println!("E92 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E92>(), std::mem::size_of::<Option<E92>>()); }
  println!("S93 {} {}", std::mem::size_of::<S93>(), std::mem::align_of::<S93>());
  let e = E93::V0(Default::default(), std::num::NonZeroU16::new(3).unwrap(), Some(&ZB)); let b = &e as *const _ as usize; if let E93::V0(x0, x1, x2) = &e { println!("E93 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E93>(), std::mem::size_of::<Option<E93>>()); }
  let s = S94 { f0: std::num::NonZeroU16::new(3).unwrap(), f1: Default::default(), f2: &ZB, f3: Default::default(), f4: Default::default() }; println!("S94 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S94>(), std::mem::size_of::<Option<S94>>());
  let e = E94::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E94::V0(x0, x1, x2) = &e { println!("E94 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E94>(), std::mem::size_of::<Option<E94>>()); }
  println!("S95 {} {}", std::mem::size_of::<S95>(), std::mem::align_of::<S95>());
  let e = E95::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E95::V0(x0, x1, x2) = &e { println!("E95 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E95>(), std::mem::size_of::<Option<E95>>()); }
  let s = S96 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S96 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S96>(), std::mem::size_of::<Option<S96>>());
  let e = E96::V1(&ZB, Default::default(), Default::default()); let b = &e as *const _ as usize; if let E96::V1(x0, x1, x2) = &e { println!("E96 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E96>(), std::mem::size_of::<Option<E96>>()); }
  println!("S97 {} {}", std::mem::size_of::<S97>(), std::mem::align_of::<S97>());
  let e = E97::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E97::V0(x0, x1) = &e { println!("E97 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E97>(), std::mem::size_of::<Option<E97>>()); }
  let s = S98 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S98 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S98>(), std::mem::size_of::<Option<S98>>());
  let e = E98::V2(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E98::V2(x0, x1) = &e { println!("E98 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E98>(), std::mem::size_of::<Option<E98>>()); }
  println!("S99 {} {}", std::mem::size_of::<S99>(), std::mem::align_of::<S99>());
  let e = E99::V0(Default::default()); let b = &e as *const _ as usize; if let E99::V0(x0) = &e { println!("E99 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E99>(), std::mem::size_of::<Option<E99>>()); }
  let s = S100 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S100 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S100>(), std::mem::size_of::<Option<S100>>());
  let e = E100::V0(Default::default()); let b = &e as *const _ as usize; if let E100::V0(x0) = &e { println!("E100 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E100>(), std::mem::size_of::<Option<E100>>()); }
  let s = S101 { f0: Default::default(), f1: Default::default() }; println!("S101 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S101>(), std::mem::size_of::<Option<S101>>());
  let e = E101::V0(std::num::NonZeroU16::new(3).unwrap(), Default::default()); let b = &e as *const _ as usize; if let E101::V0(x0, x1) = &e { println!("E101 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E101>(), std::mem::size_of::<Option<E101>>()); }
  let s = S102 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S102 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S102>(), std::mem::size_of::<Option<S102>>());
  let e = E102::V1(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E102::V1(x0, x1) = &e { println!("E102 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E102>(), std::mem::size_of::<Option<E102>>()); }
  let s = S103 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S103 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S103>(), std::mem::size_of::<Option<S103>>());
  let e = E103::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E103::V1(x0, x1, x2) = &e { println!("E103 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E103>(), std::mem::size_of::<Option<E103>>()); }
  let s = S104 { f0: Default::default(), f1: Default::default() }; println!("S104 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S104>(), std::mem::size_of::<Option<S104>>());
  let e = E104::V0(std::num::NonZeroU16::new(3).unwrap(), &ZB); let b = &e as *const _ as usize; if let E104::V0(x0, x1) = &e { println!("E104 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E104>(), std::mem::size_of::<Option<E104>>()); }
  let s = S105 { f0: Default::default(), f1: Default::default(), f2: Default::default() }; println!("S105 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S105>(), std::mem::size_of::<Option<S105>>());
  let e = E105::V0(Default::default()); let b = &e as *const _ as usize; if let E105::V0(x0) = &e { println!("E105 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E105>(), std::mem::size_of::<Option<E105>>()); }
  let s = S106 { f0: &ZB, f1: Default::default(), f2: Default::default(), f3: Default::default(), f4: Default::default() }; println!("S106 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S106>(), std::mem::size_of::<Option<S106>>());
  let e = E106::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E106::V0(x0, x1) = &e { println!("E106 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E106>(), std::mem::size_of::<Option<E106>>()); }
  let s = S107 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S107 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S107>(), std::mem::size_of::<Option<S107>>());
  let e = E107::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E107::V1(x0, x1, x2) = &e { println!("E107 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E107>(), std::mem::size_of::<Option<E107>>()); }
  let s = S108 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S108 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S108>(), std::mem::size_of::<Option<S108>>());
  let e = E108::V2(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E108::V2(x0, x1, x2) = &e { println!("E108 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E108>(), std::mem::size_of::<Option<E108>>()); }
  println!("S109 {} {}", std::mem::size_of::<S109>(), std::mem::align_of::<S109>());
  let e = E109::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E109::V0(x0, x1) = &e { println!("E109 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E109>(), std::mem::size_of::<Option<E109>>()); }
  let s = S110 { f0: Some(&ZB), f1: Default::default(), f2: Default::default() }; println!("S110 {:?} {} {}", off!(s, f0, f1, f2), std::mem::size_of::<S110>(), std::mem::size_of::<Option<S110>>());
  let e = E110::V1(Some(&ZB), Default::default()); let b = &e as *const _ as usize; if let E110::V1(x0, x1) = &e { println!("E110 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E110>(), std::mem::size_of::<Option<E110>>()); }
  let s = S111 { f0: Default::default(), f1: Default::default() }; println!("S111 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S111>(), std::mem::size_of::<Option<S111>>());
  let e = E111::V1(Some(&ZB), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E111::V1(x0, x1, x2) = &e { println!("E111 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E111>(), std::mem::size_of::<Option<E111>>()); }
  let s = S112 { f0: Default::default(), f1: Default::default(), f2: Default::default(), f3: Default::default() }; println!("S112 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S112>(), std::mem::size_of::<Option<S112>>());
  let e = E112::V0(Default::default()); let b = &e as *const _ as usize; if let E112::V0(x0) = &e { println!("E112 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E112>(), std::mem::size_of::<Option<E112>>()); }
  let s = S113 { f0: Default::default(), f1: std::num::NonZeroU16::new(3).unwrap() }; println!("S113 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S113>(), std::mem::size_of::<Option<S113>>());
  let e = E113::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E113::V1(x0, x1, x2) = &e { println!("E113 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E113>(), std::mem::size_of::<Option<E113>>()); }
  let s = S114 { f0: Default::default(), f1: Default::default(), f2: Some(&ZB), f3: Default::default(), f4: Default::default() }; println!("S114 {:?} {} {}", off!(s, f0, f1, f2, f3, f4), std::mem::size_of::<S114>(), std::mem::size_of::<Option<S114>>());
  let e = E114::V1(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E114::V1(x0, x1, x2) = &e { println!("E114 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E114>(), std::mem::size_of::<Option<E114>>()); }
  let s = S115 { f0: Default::default(), f1: Some(&ZB), f2: Default::default(), f3: Default::default() }; println!("S115 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S115>(), std::mem::size_of::<Option<S115>>());
  let e = E115::V1(&ZB, &ZB); let b = &e as *const _ as usize; if let E115::V1(x0, x1) = &e { println!("E115 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E115>(), std::mem::size_of::<Option<E115>>()); }
  println!("S116 {} {}", std::mem::size_of::<S116>(), std::mem::align_of::<S116>());
  let e = E116::V0(Default::default()); let b = &e as *const _ as usize; if let E116::V0(x0) = &e { println!("E116 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E116>(), std::mem::size_of::<Option<E116>>()); }
  println!("S117 {} {}", std::mem::size_of::<S117>(), std::mem::align_of::<S117>());
  let e = E117::V0(Default::default(), Default::default(), Default::default()); let b = &e as *const _ as usize; if let E117::V0(x0, x1, x2) = &e { println!("E117 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b), (x2 as *const _ as usize - b)], std::mem::size_of::<E117>(), std::mem::size_of::<Option<E117>>()); }
  let s = S118 { f0: Default::default(), f1: Default::default(), f2: Some(&ZB), f3: Default::default() }; println!("S118 {:?} {} {}", off!(s, f0, f1, f2, f3), std::mem::size_of::<S118>(), std::mem::size_of::<Option<S118>>());
  let e = E118::V0(Default::default(), Default::default()); let b = &e as *const _ as usize; if let E118::V0(x0, x1) = &e { println!("E118 {:?} {} {}", [(x0 as *const _ as usize - b), (x1 as *const _ as usize - b)], std::mem::size_of::<E118>(), std::mem::size_of::<Option<E118>>()); }
  let s = S119 { f0: Default::default(), f1: Default::default() }; println!("S119 {:?} {} {}", off!(s, f0, f1), std::mem::size_of::<S119>(), std::mem::size_of::<Option<S119>>());
  let e = E119::V0(Default::default()); let b = &e as *const _ as usize; if let E119::V0(x0) = &e { println!("E119 {:?} {} {}", [(x0 as *const _ as usize - b)], std::mem::size_of::<E119>(), std::mem::size_of::<Option<E119>>()); }
}
