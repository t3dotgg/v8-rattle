//! For rustc, what `lanes.rt` has for Rattle: vectors as arrays with the right alignment, computed one lane at a time. Nobody measures this build.

use core::ops::*;

#[repr(C)]
pub struct Vector<T: Lane, const N: usize>
where
    [T; N]: Aligned,
{
    lanes: [T; N],
    _align: [<[T; N] as Aligned>::As; 0],
}

/// The arrays that have the size of a vector.
pub trait Aligned: Copy {
    type As: Copy;
}

macro_rules! aligned {
    ($($As:ident $size:literal: $([$T:ident; $N:literal])*;)*) => { $(
        #[repr(align($size))]
        #[derive(Clone, Copy)]
        pub struct $As;
        $(impl Aligned for [$T; $N] {
            type As = $As;
        })*
    )* };
}

aligned! {
    As1 1: [u8; 1] [i8; 1];
    As2 2: [u8; 2] [i8; 2] [u16; 1] [i16; 1];
    As4 4: [u8; 4] [i8; 4] [u16; 2] [i16; 2] [u32; 1] [i32; 1] [f32; 1];
    As8 8: [u8; 8] [i8; 8] [u16; 4] [i16; 4] [u32; 2] [i32; 2] [f32; 2] [u64; 1] [i64; 1] [f64; 1];
    As16 16: [u8; 16] [i8; 16] [u16; 8] [i16; 8] [u32; 4] [i32; 4] [f32; 4] [u64; 2] [i64; 2] [f64; 2];
    As32 32: [u8; 32] [i8; 32] [u16; 16] [i16; 16] [u32; 8] [i32; 8] [f32; 8] [u64; 4] [i64; 4] [f64; 4];
    As64 64: [u8; 64] [i8; 64] [u16; 32] [i16; 32] [u32; 16] [i32; 16] [f32; 16] [u64; 8] [i64; 8] [f64; 8];
    As128 128: [u16; 64] [i16; 64] [u32; 32] [i32; 32] [f32; 32] [u64; 16] [i64; 16] [f64; 16];
    As256 256: [u32; 64] [i32; 64] [f32; 64] [u64; 32] [i64; 32] [f64; 32];
    As512 512: [u64; 64] [i64; 64] [f64; 64];
}

impl<T: Lane, const N: usize> Clone for Vector<T, N>
where
    [T; N]: Aligned,
{
    #[inline(always)]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Lane, const N: usize> Copy for Vector<T, N> where [T; N]: Aligned {}

/// One lane, with the arithmetic of Rattle's `Simd`: integers wrap, and a shift takes its amount modulo the width.
pub trait Lane: Copy + PartialOrd {
    type Truth: Lane;
    const ZERO: Self;
    const ONE: Self;
    fn truth(is: bool) -> Self::Truth;
    fn add(self, other: Self) -> Self;
    fn sub(self, other: Self) -> Self;
    fn mul(self, other: Self) -> Self;
    fn div(self, other: Self) -> Self;
    fn rem(self, other: Self) -> Self;
    fn neg(self) -> Self;
    fn abs(self) -> Self;
}

pub trait Bits: Lane {
    fn and(self, other: Self) -> Self;
    fn or(self, other: Self) -> Self;
    fn xor(self, other: Self) -> Self;
    fn shl(self, other: Self) -> Self;
    fn shr(self, other: Self) -> Self;
    fn not(self) -> Self;
    fn add_sat(self, other: Self) -> Self;
    fn sub_sat(self, other: Self) -> Self;
}

macro_rules! integer_lanes {
    ($($T:ident $S:ident;)*) => { $(
        impl Lane for $T {
            type Truth = $S;
            const ZERO: Self = 0;
            const ONE: Self = 1;
            fn truth(is: bool) -> $S {
                -(is as $S)
            }
            fn add(self, other: Self) -> Self {
                self.wrapping_add(other)
            }
            fn sub(self, other: Self) -> Self {
                self.wrapping_sub(other)
            }
            fn mul(self, other: Self) -> Self {
                self.wrapping_mul(other)
            }
            fn div(self, other: Self) -> Self {
                self.wrapping_div(other)
            }
            fn rem(self, other: Self) -> Self {
                self.wrapping_rem(other)
            }
            fn neg(self) -> Self {
                self.wrapping_neg()
            }
            #[allow(unused_comparisons)]
            fn abs(self) -> Self {
                if self < 0 { self.wrapping_neg() } else { self }
            }
        }

        impl Bits for $T {
            fn and(self, other: Self) -> Self {
                self & other
            }
            fn or(self, other: Self) -> Self {
                self | other
            }
            fn xor(self, other: Self) -> Self {
                self ^ other
            }
            fn shl(self, other: Self) -> Self {
                self.wrapping_shl(other as u32)
            }
            fn shr(self, other: Self) -> Self {
                self.wrapping_shr(other as u32)
            }
            fn not(self) -> Self {
                !self
            }
            fn add_sat(self, other: Self) -> Self {
                self.saturating_add(other)
            }
            fn sub_sat(self, other: Self) -> Self {
                self.saturating_sub(other)
            }
        }
    )* };
}

integer_lanes! {
    u8 i8;
    u16 i16;
    u32 i32;
    u64 i64;
    i8 i8;
    i16 i16;
    i32 i32;
    i64 i64;
}

macro_rules! float_lanes {
    ($($T:ident $S:ident;)*) => { $(
        impl Lane for $T {
            type Truth = $S;
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            fn truth(is: bool) -> $S {
                -(is as $S)
            }
            fn add(self, other: Self) -> Self {
                self + other
            }
            fn sub(self, other: Self) -> Self {
                self - other
            }
            fn mul(self, other: Self) -> Self {
                self * other
            }
            fn div(self, other: Self) -> Self {
                self / other
            }
            fn rem(self, other: Self) -> Self {
                self % other
            }
            fn neg(self) -> Self {
                -self
            }
            fn abs(self) -> Self {
                $T::abs(self)
            }
        }
    )* };
}

float_lanes! { f32 i32; f64 i64; }

impl<T: Lane, const N: usize> Vector<T, N>
where
    [T; N]: Aligned,
{
    #[inline(always)]
    fn map2(self, other: Self, f: impl Fn(T, T) -> T) -> Self {
        of(core::array::from_fn(|i| f(self.lanes[i], other.lanes[i])))
    }
    #[inline(always)]
    fn fold(self, f: impl Fn(T, T) -> T) -> T {
        self.lanes.into_iter().reduce(f).unwrap()
    }

    #[inline(always)]
    pub fn swizzle<const M: usize>(self, indices: [usize; M]) -> Vector<T, M>
    where
        [T; M]: Aligned,
    {
        of(indices.map(|i| self.lanes[i]))
    }
    /// An index counts the lanes of `self`, and then those of `other`.
    #[inline(always)]
    pub fn shuffle<const M: usize>(self, other: Self, indices: [usize; M]) -> Vector<T, M>
    where
        [T; M]: Aligned,
    {
        of(indices.map(|i| if i < N { self.lanes[i] } else { other.lanes[i - N] }))
    }
}

/// `{a, b, c, d}`, also in the value of a static.
#[inline(always)]
pub const fn of<T: Lane, const N: usize>(lanes: [T; N]) -> Vector<T, N>
where
    [T; N]: Aligned,
{
    Vector { lanes, _align: [] }
}

/// The same number in each lane.
#[inline(always)]
pub fn splat<T: Lane, const N: usize>(value: T) -> Vector<T, N>
where
    [T; N]: Aligned,
{
    of([value; N])
}

/// `v[i]`. The index isn't checked.
#[inline(always)]
pub unsafe fn get<T: Lane, const N: usize>(v: Vector<T, N>, i: isize) -> T
where
    [T; N]: Aligned,
{
    unsafe { *v.lanes.as_ptr().offset(i) }
}

/// The numbers that `as` makes of others.
pub trait CastTo<To>: Lane {
    fn cast(self) -> To;
}

macro_rules! casts {
    ($($From:ident)* => $To:tt) => { $(casts!(@ $From $To);)* };
    (@ $From:ident ($($To:ident)*)) => { $(
        impl CastTo<$To> for $From {
            fn cast(self) -> $To {
                self as $To
            }
        }
    )* };
}

casts! { u8 u16 u32 u64 i8 i16 i32 i64 f32 f64 => (u8 u16 u32 u64 i8 i16 i32 i64 f32 f64) }

/// `__builtin_convertvector`, as `as` does it for each lane.
#[inline(always)]
pub fn convert<To: Lane, From: CastTo<To>, const N: usize>(v: Vector<From, N>) -> Vector<To, N>
where
    [From; N]: Aligned,
    [To; N]: Aligned,
{
    of(v.lanes.map(|it| it.cast()))
}

macro_rules! operators {
    ($($bound:ident: $Trait:ident $method:ident;)*) => { $(
        impl<T: $bound, const N: usize> $Trait for Vector<T, N>
        where
            [T; N]: Aligned,
        {
            type Output = Self;
            #[inline(always)]
            fn $method(self, other: Self) -> Self {
                self.map2(other, |a, b| $bound::$method(a, b))
            }
        }
    )* };
}

impl<T: Lane, const N: usize> Neg for Vector<T, N>
where
    [T; N]: Aligned,
{
    type Output = Self;
    #[inline(always)]
    fn neg(self) -> Self {
        of(self.lanes.map(Lane::neg))
    }
}

impl<T: Bits, const N: usize> Not for Vector<T, N>
where
    [T; N]: Aligned,
{
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self {
        of(self.lanes.map(Bits::not))
    }
}

operators! {
    Lane: Add add;
    Lane: Sub sub;
    Lane: Mul mul;
    Lane: Div div;
    Lane: Rem rem;
    Bits: Shl shl;
    Bits: Shr shr;
}

macro_rules! bit_operators {
    ($($Trait:ident $method:ident $lane:ident;)*) => { $(
        impl<T: Bits, const N: usize> $Trait for Vector<T, N>
        where
            [T; N]: Aligned,
        {
            type Output = Self;
            #[inline(always)]
            fn $method(self, other: Self) -> Self {
                self.map2(other, |a, b| Bits::$lane(a, b))
            }
        }
    )* };
}

bit_operators! {
    BitAnd bitand and;
    BitOr bitor or;
    BitXor bitxor xor;
}

/// What depends on the type of the lanes.
pub trait Numbers: Copy {
    type Lane: Copy;
    /// Signed numbers of the same width, -1 for true and 0 for false.
    type Truth: Copy;
    fn eq(self, other: Self) -> Self::Truth;
    fn ne(self, other: Self) -> Self::Truth;
    fn lt(self, other: Self) -> Self::Truth;
    fn le(self, other: Self) -> Self::Truth;
    fn select(mask: Self::Truth, a: Self, b: Self) -> Self;
    fn bits(self) -> u64;
    fn min(self, other: Self) -> Self;
    fn max(self, other: Self) -> Self;
    fn abs(self) -> Self;
    /// The operator `-` is only there for signed lanes.
    fn neg(self) -> Self;
    fn sum(self) -> Self::Lane;
    fn product(self) -> Self::Lane;
}

/// What comparisons give.
pub trait Truths: Copy {
    fn movemask(self) -> u64;
}

/// What only integers have.
pub trait Integers: Numbers {
    fn add_sat(self, other: Self) -> Self;
    fn sub_sat(self, other: Self) -> Self;
    fn least(self) -> Self::Lane;
    fn greatest(self) -> Self::Lane;
    fn all_ones(self) -> Self::Lane;
    fn any_ones(self) -> Self::Lane;
    fn odd_ones(self) -> Self::Lane;
}

macro_rules! comparisons {
    ($($name:ident $op:tt)*) => { $(
        #[inline(always)]
        fn $name(self, other: Self) -> Self::Truth {
            of(core::array::from_fn(|i| T::truth(self.lanes[i] $op other.lanes[i])))
        }
    )* };
}

impl<T: Lane, const N: usize> Numbers for Vector<T, N>
where
    [T; N]: Aligned,
    [T::Truth; N]: Aligned,
{
    type Lane = T;
    type Truth = Vector<T::Truth, N>;
    comparisons! { eq == ne != lt < le <= }
    #[inline(always)]
    fn select(mask: Self::Truth, a: Self, b: Self) -> Self {
        of(core::array::from_fn(|i| if mask.lanes[i] != T::Truth::ZERO { a.lanes[i] } else { b.lanes[i] }))
    }
    #[inline(always)]
    fn bits(self) -> u64 {
        (0..N).fold(0, |bits, i| bits | ((self.lanes[i] != T::ZERO) as u64) << i)
    }
    #[inline(always)]
    fn min(self, other: Self) -> Self {
        self.map2(other, |a, b| if b < a || a != a { b } else { a })
    }
    #[inline(always)]
    fn max(self, other: Self) -> Self {
        self.map2(other, |a, b| if b > a || a != a { b } else { a })
    }
    #[inline(always)]
    fn abs(self) -> Self {
        of(self.lanes.map(Lane::abs))
    }
    #[inline(always)]
    fn neg(self) -> Self {
        of(self.lanes.map(Lane::neg))
    }
    #[inline(always)]
    fn sum(self) -> T {
        self.fold(Lane::add)
    }
    #[inline(always)]
    fn product(self) -> T {
        self.fold(Lane::mul)
    }
}

impl<T: Bits, const N: usize> Integers for Vector<T, N>
where
    [T; N]: Aligned,
    [T::Truth; N]: Aligned,
{
    #[inline(always)]
    fn add_sat(self, other: Self) -> Self {
        self.map2(other, Bits::add_sat)
    }
    #[inline(always)]
    fn sub_sat(self, other: Self) -> Self {
        self.map2(other, Bits::sub_sat)
    }
    #[inline(always)]
    fn least(self) -> T {
        self.fold(|a, b| if b < a { b } else { a })
    }
    #[inline(always)]
    fn greatest(self) -> T {
        self.fold(|a, b| if b > a { b } else { a })
    }
    #[inline(always)]
    fn all_ones(self) -> T {
        self.fold(Bits::and)
    }
    #[inline(always)]
    fn any_ones(self) -> T {
        self.fold(Bits::or)
    }
    #[inline(always)]
    fn odd_ones(self) -> T {
        self.fold(Bits::xor)
    }
}

macro_rules! truths {
    ($($T:ident)*) => { $(
        impl<const N: usize> Truths for Vector<$T, N>
        where
            [$T; N]: Aligned,
        {
            #[inline(always)]
            fn movemask(self) -> u64 {
                (0..N).fold(0, |bits, i| bits | ((self.lanes[i] < 0) as u64) << i)
            }
        }
    )* };
}

truths! { i8 i16 i32 i64 }
