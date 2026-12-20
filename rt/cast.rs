//! Casts that mean something else in Rust, or that it hasn't.
//!
//! What a float becomes that an integer can't hold is undefined in C++, and V8 relies on what x86-64 does: `cvttsd2si` gives the lowest number.
//! Rust's `as` gives the nearest number, or 0 for NaN. These functions give what clang's code gives on a processor without AVX-512.

#[cfg(not(feature = "interpret"))]
use crate::plain;

/// In Rattle's own semantics the casts of `plain.rt` promise that nothing is lost. The interpreter holds us to that, so it gets the same numbers in another way.
#[cfg(feature = "interpret")]
mod plain {
    pub use crate::plain::transmute;
    pub fn f64_to_i64(x: f64) -> i64 {
        if x >= -9223372036854775808.0 && x < 9223372036854775808.0 { x as i64 } else { i64::MIN }
    }
    pub fn f32_to_i64(x: f32) -> i64 {
        f64_to_i64(x as f64)
    }
    pub fn f64_to_i32(x: f64) -> i32 {
        super::narrow(f64_to_i64(x))
    }
    pub fn f32_to_i32(x: f32) -> i32 {
        super::narrow(f32_to_i64(x))
    }
}

/// The number, if the lower half of `wide` is the same number, and else the lowest one.
#[inline(always)]
fn narrow(wide: i64) -> i32 {
    if wide as i32 as i64 == wide { wide as i32 } else { i32::MIN }
}

#[inline(always)]
pub fn f64_to_i32(x: f64) -> i32 {
    if cfg!(debug_assertions) { narrow(plain::f64_to_i64(x)) } else { plain::f64_to_i32(x) }
}

#[inline(always)]
pub fn f32_to_i32(x: f32) -> i32 {
    if cfg!(debug_assertions) { narrow(plain::f32_to_i64(x)) } else { plain::f32_to_i32(x) }
}

#[inline(always)]
pub fn f64_to_i64(x: f64) -> i64 {
    plain::f64_to_i64(x)
}

#[inline(always)]
pub fn f32_to_i64(x: f32) -> i64 {
    plain::f32_to_i64(x)
}

#[inline(always)]
pub fn f64_to_u64(x: f64) -> u64 {
    let low = f64_to_i64(x);
    let high = f64_to_i64(x - 9223372036854775808.0);
    ((high & (low >> 63)) | low) as u64
}

#[inline(always)]
pub fn f32_to_u64(x: f32) -> u64 {
    let low = f32_to_i64(x);
    let high = f32_to_i64(x - 9223372036854775808.0);
    ((high & (low >> 63)) | low) as u64
}

macro_rules! through {
    ($($name:ident $from:ty, $to:ty, $over:ident;)*) => { $(
        #[inline(always)]
        pub fn $name(x: $from) -> $to {
            $over(x) as $to
        }
    )* };
}
through! {
    f64_to_i8 f64, i8, f64_to_i32;
    f64_to_u8 f64, u8, f64_to_i32;
    f64_to_i16 f64, i16, f64_to_i32;
    f64_to_u16 f64, u16, f64_to_i32;
    f64_to_u32 f64, u32, f64_to_i64;
    f64_to_isize f64, isize, f64_to_i64;
    f64_to_usize f64, usize, f64_to_u64;
    f32_to_i8 f32, i8, f32_to_i32;
    f32_to_u8 f32, u8, f32_to_i32;
    f32_to_i16 f32, i16, f32_to_i32;
    f32_to_u16 f32, u16, f32_to_i32;
    f32_to_u32 f32, u32, f32_to_i64;
    f32_to_isize f32, isize, f32_to_i64;
    f32_to_usize f32, usize, f32_to_u64;
}

// Clang calls a function of its library for these, which gives the nearest number.
#[inline(always)]
pub fn f64_to_i128(x: f64) -> i128 {
    x as i128
}
#[inline(always)]
pub fn f64_to_u128(x: f64) -> u128 {
    x as u128
}
#[inline(always)]
pub fn f32_to_i128(x: f32) -> i128 {
    x as i128
}
#[inline(always)]
pub fn f32_to_u128(x: f32) -> u128 {
    x as u128
}

/// Also true for NaN.
#[inline(always)]
pub fn f64_to_bool(x: f64) -> bool {
    x != 0.0
}

#[inline(always)]
pub fn f32_to_bool(x: f32) -> bool {
    x != 0.0
}

/// The bytes of a value as another type of the same size: `__builtin_bit_cast`.
#[inline(always)]
pub unsafe fn bit_cast<From: Copy, To: Copy>(from: From) -> To {
    plain::transmute::<From, To>(from)
}

/// A value of up to 8 bytes as the word that a call would pass it in.
#[inline(always)]
pub unsafe fn word_of<T: Copy>(value: T) -> u64 {
    let mut word = 0u64;
    (&raw mut word).cast::<T>().write(value);
    word
}
