//! `long double`, which x64 has in 80 bits. V8 computes with it in one place. Rust has no such type, so C does all of it (native/long_double.c).

use core::mem::zeroed;

#[allow(non_camel_case_types)]
#[repr(C, align(16))]
#[derive(Clone, Copy)]
pub struct f80([u64; 2]);

#[cfg(feature = "swap")]
use crate::libc::*;

#[cfg(not(feature = "swap"))]
unsafe extern "C" {
    fn rt_f80_from_f64(to: *mut f80, x: f64);
    fn rt_f80_from_i64(to: *mut f80, x: i64);
    fn rt_f80_from_u64(to: *mut f80, x: u64);
    fn rt_f80_to_f64(x: *const f80) -> f64;
    fn rt_f80_to_f32(x: *const f80) -> f32;
    fn rt_f80_to_i64(x: *const f80) -> i64;
    fn rt_f80_to_u64(x: *const f80) -> u64;
    fn rt_f80_add(to: *mut f80, x: *const f80, y: *const f80);
    fn rt_f80_sub(to: *mut f80, x: *const f80, y: *const f80);
    fn rt_f80_mul(to: *mut f80, x: *const f80, y: *const f80);
    fn rt_f80_div(to: *mut f80, x: *const f80, y: *const f80);
    fn rt_f80_pow(to: *mut f80, x: *const f80, y: *const f80);
    fn rt_f80_compare(x: *const f80, y: *const f80) -> i32;
}

/// The number with these bits: 64 of the mantissa, and 16 of the sign and the exponent.
pub const fn f80_from_bits(mantissa: u64, exponent: u16) -> f80 {
    f80([mantissa, exponent as u64])
}

macro_rules! from {
    ($($name:ident $native:ident $number:ident;)*) => { $(
        pub unsafe fn $name(x: $number) -> f80 {
            unsafe {
                let mut to: f80 = zeroed();
                $native(&raw mut to, x);
                to
            }
        }
    )* };
}
from! { f80_from_f64 rt_f80_from_f64 f64; f80_from_i64 rt_f80_from_i64 i64; f80_from_u64 rt_f80_from_u64 u64; }

macro_rules! to {
    ($($name:ident $native:ident $number:ident;)*) => { $(
        pub unsafe fn $name(x: f80) -> $number {
            unsafe { $native(&raw const x) }
        }
    )* };
}
to! { f80_to_f64 rt_f80_to_f64 f64; f80_to_f32 rt_f80_to_f32 f32; f80_to_i64 rt_f80_to_i64 i64; f80_to_u64 rt_f80_to_u64 u64; }

macro_rules! two {
    ($($name:ident $native:ident;)*) => { $(
        pub unsafe fn $name(x: f80, y: f80) -> f80 {
            unsafe {
                let mut to: f80 = zeroed();
                $native(&raw mut to, &raw const x, &raw const y);
                to
            }
        }
    )* };
}
two! { f80_add rt_f80_add; f80_sub rt_f80_sub; f80_mul rt_f80_mul; f80_div rt_f80_div; f80_pow rt_f80_pow; }

pub unsafe fn f80_eq(x: f80, y: f80) -> bool {
    unsafe { rt_f80_compare(&raw const x, &raw const y) == 1 }
}

pub unsafe fn f80_lt(x: f80, y: f80) -> bool {
    unsafe { rt_f80_compare(&raw const x, &raw const y) == 0 }
}

pub unsafe fn f80_le(x: f80, y: f80) -> bool {
    unsafe { rt_f80_compare(&raw const x, &raw const y) < 2 }
}

/// The other sign.
pub unsafe fn f80_neg(x: f80) -> f80 {
    f80([x.0[0], x.0[1] ^ 0x8000])
}

/// The questions of `<math.h>`: the exponent has 15 bits, and the highest of the mantissa's 64 is written out.
impl crate::math::Float for f80 {
    fn is_nan(self) -> bool {
        self.0[1] & 0x7fff == 0x7fff && self.0[0] << 1 != 0
    }
    fn is_inf(self) -> bool {
        self.0[1] & 0x7fff == 0x7fff && self.0[0] << 1 == 0
    }
    fn is_finite(self) -> bool {
        self.0[1] & 0x7fff != 0x7fff
    }
    fn is_normal(self) -> bool {
        self.0[1] & 0x7fff != 0 && self.0[1] & 0x7fff != 0x7fff
    }
    fn is_zero(self) -> bool {
        self.0[1] & 0x7fff == 0 && self.0[0] == 0
    }
    fn has_sign(self) -> bool {
        self.0[1] & 0x8000 != 0
    }
}
