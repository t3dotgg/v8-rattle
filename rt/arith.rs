//! Division, and arithmetic that clang has builtins for.

pub use crate::plain::Divide;

/// `a / b` of integers: one instruction, where Rust's operator and `wrapping_div` have tests.
#[inline(always)]
pub fn div<T: Divide>(a: T, b: T) -> T {
    a.quotient(b)
}

/// `a % b` of integers
#[inline(always)]
pub fn rem<T: Divide>(a: T, b: T) -> T {
    a.remainder(b)
}

/// `std::max`. For two floats of which one isn't a number it is `a`, where `f64::max` gives the other one.
#[inline(always)]
pub fn max<T: Copy + PartialOrd>(a: T, b: T) -> T {
    if a < b { b } else { a }
}

/// `std::min`
#[inline(always)]
pub fn min<T: Copy + PartialOrd>(a: T, b: T) -> T {
    if b < a { b } else { a }
}

/// `std::clamp`
#[inline(always)]
pub fn clamp<T: Copy + PartialOrd>(a: T, low: T, high: T) -> T {
    if a < low {
        low
    } else if high < a {
        high
    } else {
        a
    }
}

/// `a * b` as 128 bits, of which this is the upper half.
#[inline(always)]
pub fn mulhi_u64(a: u64, b: u64) -> u64 {
    ((a as u128).wrapping_mul(b as u128) >> 64) as u64
}

#[inline(always)]
pub fn mulhi_i64(a: i64, b: i64) -> i64 {
    ((a as i128).wrapping_mul(b as i128) >> 64) as i64
}

#[inline(always)]
pub fn mulhi_u32(a: u32, b: u32) -> u32 {
    ((a as u64).wrapping_mul(b as u64) >> 32) as u32
}

#[inline(always)]
pub fn mulhi_i32(a: i32, b: i32) -> i32 {
    ((a as i64).wrapping_mul(b as i64) >> 32) as i32
}

/// `__builtin_addc` and its relatives: `a + b + carry`, where `carry` is 0 or 1. `*over` gets the next carry.
#[inline(always)]
pub unsafe fn addc<T: Carrying>(a: T, b: T, carry: T, over: *mut T) -> T {
    T::add_carry(a, b, carry, over)
}

/// `__builtin_subc` and its relatives: `a - b - borrow`
#[inline(always)]
pub unsafe fn subc<T: Carrying>(a: T, b: T, borrow: T, over: *mut T) -> T {
    T::subtract_borrow(a, b, borrow, over)
}

pub trait Carrying: Copy {
    unsafe fn add_carry(self, other: Self, carry: Self, over: *mut Self) -> Self;
    unsafe fn subtract_borrow(self, other: Self, borrow: Self, over: *mut Self) -> Self;
}

macro_rules! carrying {
    ($($name:ty)*) => { $(impl Carrying for $name {
        #[inline(always)]
        unsafe fn add_carry(self, other: Self, carry: Self, over: *mut Self) -> Self {
            let (sum, first) = self.overflowing_add(other);
            let (sum, second) = sum.overflowing_add(carry);
            *over = (first | second) as $name;
            sum
        }
        #[inline(always)]
        unsafe fn subtract_borrow(self, other: Self, borrow: Self, over: *mut Self) -> Self {
            let (rest, first) = self.overflowing_sub(other);
            let (rest, second) = rest.overflowing_sub(borrow);
            *over = (first | second) as $name;
            rest
        }
    })* };
}
carrying! { u8 u16 u32 u64 usize }

/// x64's `divq`: 128 bits by 64, for a `high` that is less than the divisor. `*remainder` gets the rest.
#[inline(always)]
pub unsafe fn div_wide(high: usize, low: usize, divisor: usize, remainder: *mut usize) -> usize {
    let quotient = div((high as u128) << 64 | low as u128, divisor as u128) as usize;
    *remainder = low.wrapping_sub(quotient.wrapping_mul(divisor));
    quotient
}

macro_rules! overflow {
    ($($name:ident $method:ident;)*) => { $(
        /// `__builtin_*_overflow`: writes the wrapped result, and returns whether it isn't the exact one.
        #[inline(always)]
        pub unsafe fn $name<T: Overflowing>(a: T, b: T, result: *mut T) -> bool {
            let (value, is_over) = T::$method(a, b);
            *result = value;
            is_over
        }
    )* };
}
overflow! { add_overflow adding; sub_overflow subtracting; mul_overflow multiplying; }

pub trait Overflowing: Copy {
    fn adding(self, other: Self) -> (Self, bool);
    fn subtracting(self, other: Self) -> (Self, bool);
    fn multiplying(self, other: Self) -> (Self, bool);
}

macro_rules! overflowing {
    ($($name:ty)*) => { $(impl Overflowing for $name {
        #[inline(always)]
        fn adding(self, other: Self) -> (Self, bool) {
            self.overflowing_add(other)
        }
        #[inline(always)]
        fn subtracting(self, other: Self) -> (Self, bool) {
            self.overflowing_sub(other)
        }
        #[inline(always)]
        fn multiplying(self, other: Self) -> (Self, bool) {
            self.overflowing_mul(other)
        }
    })* };
}
overflowing! { i8 u8 i16 u16 i32 u32 i64 u64 isize usize }

// `__builtin_clz` and so on. For 0, where C++ says nothing, these give the number of bits, as `lzcnt` and `tzcnt` do.
#[inline(always)]
pub fn clz(x: u32) -> i32 {
    x.leading_zeros() as i32
}
#[inline(always)]
pub fn clzll(x: u64) -> i32 {
    x.leading_zeros() as i32
}
#[inline(always)]
pub fn ctz(x: u32) -> i32 {
    x.trailing_zeros() as i32
}
#[inline(always)]
pub fn ctzll(x: u64) -> i32 {
    x.trailing_zeros() as i32
}
#[inline(always)]
pub fn popcount(x: u32) -> i32 {
    x.count_ones() as i32
}
#[inline(always)]
pub fn popcountll(x: u64) -> i32 {
    x.count_ones() as i32
}
/// One more than the index of the lowest bit that is set, or 0.
#[inline(always)]
pub fn ffs(x: i32) -> i32 {
    if x == 0 { 0 } else { (x.trailing_zeros() as i32).wrapping_add(1) }
}
#[inline(always)]
pub fn ffsll(x: i64) -> i32 {
    if x == 0 { 0 } else { (x.trailing_zeros() as i32).wrapping_add(1) }
}
#[inline(always)]
pub fn parity(x: u32) -> i32 {
    (x.count_ones() & 1) as i32
}
#[inline(always)]
pub fn parityll(x: u64) -> i32 {
    (x.count_ones() & 1) as i32
}
/// The number of bits below the top one that are equal to it.
#[inline(always)]
pub fn clrsb(x: i32) -> i32 {
    ((x ^ (x >> 31)).leading_zeros() as i32).wrapping_sub(1)
}
#[inline(always)]
pub fn clrsbll(x: i64) -> i32 {
    ((x ^ (x >> 63)).leading_zeros() as i32).wrapping_sub(1)
}

// Floats.

/// `a * b + c`, rounded once.
#[inline(always)]
pub fn fma(a: f64, b: f64, c: f64) -> f64 {
    a.mul_add(b, c)
}
#[inline(always)]
pub fn fmaf(a: f32, b: f32, c: f32) -> f32 {
    a.mul_add(b, c)
}
