// From third_party/re2/src/re2/perl_groups.cc

use crate::third_party::re2::src::re2::unicode_groups::{UGroup, URange16, URange32};

pub static code1: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0x30, hi: 0x39 }]);

pub static code2: rt::Const<[URange16; 3]> =
    rt::Const::new([URange16 { lo: 9, hi: 0xa }, URange16 { lo: 0xc, hi: 0xd }, URange16 { lo: 0x20, hi: 0x20 }]);

pub static code3: rt::Const<[URange16; 4]> = rt::Const::new([
    URange16 { lo: 0x30, hi: 0x39 },
    URange16 { lo: 0x41, hi: 0x5a },
    URange16 { lo: 0x5f, hi: 0x5f },
    URange16 { lo: 0x61, hi: 0x7a },
]);

pub static perl_groups: rt::Const<[UGroup; 6]> = rt::Const::new([
    UGroup {
        name: c"\\d".as_ptr(),
        sign: 1,
        r16: code1.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"\\D".as_ptr(),
        sign: -1,
        r16: code1.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"\\s".as_ptr(),
        sign: 1,
        r16: code2.p() as *const URange16,
        nr16: 3,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"\\S".as_ptr(),
        sign: -1,
        r16: code2.p() as *const URange16,
        nr16: 3,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"\\w".as_ptr(),
        sign: 1,
        r16: code3.p() as *const URange16,
        nr16: 4,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"\\W".as_ptr(),
        sign: -1,
        r16: code3.p() as *const URange16,
        nr16: 4,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
]);

pub static num_perl_groups: rt::Const<i32> = rt::Const::new(6);

pub static code4: rt::Const<[URange16; 3]> =
    rt::Const::new([URange16 { lo: 0x30, hi: 0x39 }, URange16 { lo: 0x41, hi: 0x5a }, URange16 { lo: 0x61, hi: 0x7a }]);

pub static code5: rt::Const<[URange16; 2]> =
    rt::Const::new([URange16 { lo: 0x41, hi: 0x5a }, URange16 { lo: 0x61, hi: 0x7a }]);

pub static code6: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0, hi: 0x7f }]);

pub static code7: rt::Const<[URange16; 2]> =
    rt::Const::new([URange16 { lo: 9, hi: 9 }, URange16 { lo: 0x20, hi: 0x20 }]);

pub static code8: rt::Const<[URange16; 2]> =
    rt::Const::new([URange16 { lo: 0, hi: 0x1f }, URange16 { lo: 0x7f, hi: 0x7f }]);

pub static code9: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0x30, hi: 0x39 }]);

pub static code10: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0x21, hi: 0x7e }]);

pub static code11: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0x61, hi: 0x7a }]);

pub static code12: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0x20, hi: 0x7e }]);

pub static code13: rt::Const<[URange16; 4]> = rt::Const::new([
    URange16 { lo: 0x21, hi: 0x2f },
    URange16 { lo: 0x3a, hi: 0x40 },
    URange16 { lo: 0x5b, hi: 0x60 },
    URange16 { lo: 0x7b, hi: 0x7e },
]);

pub static code14: rt::Const<[URange16; 2]> =
    rt::Const::new([URange16 { lo: 9, hi: 0xd }, URange16 { lo: 0x20, hi: 0x20 }]);

pub static code15: rt::Const<[URange16; 1]> = rt::Const::new([URange16 { lo: 0x41, hi: 0x5a }]);

pub static code16: rt::Const<[URange16; 4]> = rt::Const::new([
    URange16 { lo: 0x30, hi: 0x39 },
    URange16 { lo: 0x41, hi: 0x5a },
    URange16 { lo: 0x5f, hi: 0x5f },
    URange16 { lo: 0x61, hi: 0x7a },
]);

pub static code17: rt::Const<[URange16; 3]> =
    rt::Const::new([URange16 { lo: 0x30, hi: 0x39 }, URange16 { lo: 0x41, hi: 0x46 }, URange16 { lo: 0x61, hi: 0x66 }]);

pub static posix_groups: rt::Const<[UGroup; 28]> = rt::Const::new([
    UGroup {
        name: c"[:alnum:]".as_ptr(),
        sign: 1,
        r16: code4.p() as *const URange16,
        nr16: 3,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^alnum:]".as_ptr(),
        sign: -1,
        r16: code4.p() as *const URange16,
        nr16: 3,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:alpha:]".as_ptr(),
        sign: 1,
        r16: code5.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^alpha:]".as_ptr(),
        sign: -1,
        r16: code5.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:ascii:]".as_ptr(),
        sign: 1,
        r16: code6.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^ascii:]".as_ptr(),
        sign: -1,
        r16: code6.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:blank:]".as_ptr(),
        sign: 1,
        r16: code7.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^blank:]".as_ptr(),
        sign: -1,
        r16: code7.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:cntrl:]".as_ptr(),
        sign: 1,
        r16: code8.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^cntrl:]".as_ptr(),
        sign: -1,
        r16: code8.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:digit:]".as_ptr(),
        sign: 1,
        r16: code9.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^digit:]".as_ptr(),
        sign: -1,
        r16: code9.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:graph:]".as_ptr(),
        sign: 1,
        r16: code10.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^graph:]".as_ptr(),
        sign: -1,
        r16: code10.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:lower:]".as_ptr(),
        sign: 1,
        r16: code11.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^lower:]".as_ptr(),
        sign: -1,
        r16: code11.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:print:]".as_ptr(),
        sign: 1,
        r16: code12.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^print:]".as_ptr(),
        sign: -1,
        r16: code12.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:punct:]".as_ptr(),
        sign: 1,
        r16: code13.p() as *const URange16,
        nr16: 4,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^punct:]".as_ptr(),
        sign: -1,
        r16: code13.p() as *const URange16,
        nr16: 4,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:space:]".as_ptr(),
        sign: 1,
        r16: code14.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^space:]".as_ptr(),
        sign: -1,
        r16: code14.p() as *const URange16,
        nr16: 2,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:upper:]".as_ptr(),
        sign: 1,
        r16: code15.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^upper:]".as_ptr(),
        sign: -1,
        r16: code15.p() as *const URange16,
        nr16: 1,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:word:]".as_ptr(),
        sign: 1,
        r16: code16.p() as *const URange16,
        nr16: 4,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^word:]".as_ptr(),
        sign: -1,
        r16: code16.p() as *const URange16,
        nr16: 4,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:xdigit:]".as_ptr(),
        sign: 1,
        r16: code17.p() as *const URange16,
        nr16: 3,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
    UGroup {
        name: c"[:^xdigit:]".as_ptr(),
        sign: -1,
        r16: code17.p() as *const URange16,
        nr16: 3,
        r32: std::ptr::null::<URange32>(),
        nr32: 0,
    },
]);

pub static num_posix_groups: rt::Const<i32> = rt::Const::new(28);
