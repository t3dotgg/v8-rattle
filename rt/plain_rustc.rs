//! For rustc, what `plain.rt` has for Rattle.

use core::arch::x86_64::{_mm_cvttsd_si32, _mm_cvttsd_si64, _mm_cvttss_si32, _mm_cvttss_si64, _mm_set_sd, _mm_set_ss};

#[inline(always)]
pub fn f64_to_i32(x: f64) -> i32 {
    unsafe { _mm_cvttsd_si32(_mm_set_sd(x)) }
}

#[inline(always)]
pub fn f32_to_i32(x: f32) -> i32 {
    unsafe { _mm_cvttss_si32(_mm_set_ss(x)) }
}

#[inline(always)]
pub fn f64_to_i64(x: f64) -> i64 {
    unsafe { _mm_cvttsd_si64(_mm_set_sd(x)) }
}

#[inline(always)]
pub fn f32_to_i64(x: f32) -> i64 {
    unsafe { _mm_cvttss_si64(_mm_set_ss(x)) }
}

#[inline(always)]
pub const unsafe fn transmute<From, To>(value: From) -> To {
    let value = core::mem::ManuallyDrop::new(value);
    unsafe { core::mem::transmute_copy::<core::mem::ManuallyDrop<From>, To>(&value) }
}

/// Division. Rust has a test for a divisor of 0 of its own.
pub trait Divide: Copy {
    fn quotient(self, by: Self) -> Self;
    fn remainder(self, by: Self) -> Self;
}

macro_rules! divides {
    ($($name:ty)*) => { $(impl Divide for $name {
        #[inline(always)]
        fn quotient(self, by: Self) -> Self {
            self.wrapping_div(by)
        }
        #[inline(always)]
        fn remainder(self, by: Self) -> Self {
            self.wrapping_rem(by)
        }
    })* };
}
divides! { i8 u8 i16 u16 i32 u32 i64 u64 isize usize i128 u128 }
