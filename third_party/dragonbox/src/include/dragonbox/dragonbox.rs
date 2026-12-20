// Copyright 2020-2025 Junekey Jeon
//
// The contents of this file may be used under the terms of
// the Apache License v2.0 with LLVM Exceptions.
//
//    (See accompanying file LICENSE-Apache or copy at
//     https://llvm.org/foundation/relicensing/LICENSE.txt)
//
// Alternatively, the contents of this file may be used under the terms of
// the Boost Software License, Version 1.0.
//    (See accompanying file LICENSE-Boost or copy at
//     https://www.boost.org/LICENSE_1_0.txt)
//
// Unless required by applicable law or agreed to in writing, this software
// is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.
//
// From third_party/dragonbox/src/include/dragonbox/dragonbox.h

use crate::lib::bit;

//
// Utilities for static data.

/// Including <array> is an overkill.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct array {
    pub data: [Uint128; 619],
}

impl array {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const Uint128 { &raw const (*this).data as *const Uint128 }
}

/// Platforms may require special instructions for reading static data declared with
/// JKJ_STATIC_DATA_SECTION. Users can specify such instructions by defining the macro
/// JKJ_READ_STATIC_DATA.
#[inline]
pub unsafe fn read_static_data(ptr: *const Uint128) -> Uint128 { *ptr }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct value_bits {
    pub _empty: u8,
}

impl value_bits {
    pub const VALUE: usize = 64;
}

#[inline]
pub unsafe fn bit_cast(from: *const f64) -> usize { bit::bit_cast(from) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Ieee754Binary64 {
    pub _empty: u8,
}

impl Ieee754Binary64 {
    pub const TOTAL_BITS: i32 = 64;

    pub const SIGNIFICAND_BITS: i32 = 52;

    pub const EXPONENT_BITS: i32 = 11;

    pub const MIN_EXPONENT: i32 = -1022;

    pub const EXPONENT_BIAS: i32 = -1023;
}

/// A floating-point format traits class defines ways to interpret a bit pattern of given size as
/// an encoding of floating-point number. This is an implementation of such a traits class,
/// supporting ways to interpret IEEE-754 binary floating-point numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ieee754_binary_traits {
    pub _empty: u8,
}

impl ieee754_binary_traits {
    pub const CARRIER_BITS: i32 = value_bits::VALUE as i32;

    /// Extract exponent bits from a bit pattern.
    /// The result must be aligned to the LSB so that there is no additional zero paddings
    /// on the right. This function does not do bias adjustment.
    #[inline]
    pub unsafe fn extract_exponent_bits(u: usize) -> i32 {
        u.wrapping_shr(Ieee754Binary64::SIGNIFICAND_BITS as u32) as i32 & ((1 << Ieee754Binary64::EXPONENT_BITS) - 1)
    }

    /// Remove the exponent bits and extract significand bits together with the sign bit.
    #[inline]
    pub unsafe fn remove_exponent_bits(u: usize) -> usize {
        u & !(((1 << Ieee754Binary64::EXPONENT_BITS) - 1) << Ieee754Binary64::SIGNIFICAND_BITS)
    }

    /// Shift the obtained signed significand bits to the left by 1 to remove the sign bit.
    #[inline]
    pub unsafe fn remove_sign_bit_and_shift(u: usize) -> usize {
        (u << 1) & ((((1 << (Ieee754Binary64::TOTAL_BITS - 1)) - 1) << 1) | 1)
    }

    #[inline]
    pub unsafe fn is_positive(u: usize) -> bool {
        u < 1 << (Ieee754Binary64::SIGNIFICAND_BITS + Ieee754Binary64::EXPONENT_BITS)
    }

    #[inline]
    pub unsafe fn is_negative(u: usize) -> bool { !Self::is_positive(u) }

    #[inline]
    pub unsafe fn has_even_significand_bits(u: usize) -> bool { u % 2 == 0 }
}

/// Convert between bit patterns stored in carrier_uint and instances of an actual
/// floating-point type. Depending on format and carrier_uint, this operation might not
/// be possible for some specific bit patterns. However, the contract is that u always
/// denotes a valid bit pattern, so the functions here are assumed to be noexcept.
/// Users might specialize this class to change the behavior for certain types.
/// The default provided by the library is to treat the given floating-point type Float as either
/// IEEE-754 binary32 or IEEE-754 binary64, depending on the bitwise size of Float.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct default_float_bit_carrier_conversion_traits {
    pub _empty: u8,
}

impl default_float_bit_carrier_conversion_traits {
    /// Converts the floating-point type into the bit-carrier unsigned integer type.
    #[inline]
    pub unsafe fn float_to_carrier(x: f64) -> usize { bit_cast(&raw const x) }
}

// Convenient wrappers for floating-point traits classes.
// In order to reduce the argument passing overhead, these classes should be as simple as
// possible (e.g., no inheritance, no private non-static data member, etc.; this is an
// unfortunate fact about common ABI convention).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct signed_significand_bits {
    pub u: usize,
}

impl signed_significand_bits {
    #[inline]
    pub unsafe fn new(bit_pattern: usize) -> Self { Self { u: bit_pattern } }

    /// Shift the obtained signed significand bits to the left by 1 to remove the sign bit.
    #[inline]
    pub unsafe fn remove_sign_bit_and_shift(self) -> usize { ieee754_binary_traits::remove_sign_bit_and_shift(self.u) }

    #[inline]
    pub unsafe fn is_negative(self) -> bool { ieee754_binary_traits::is_negative(self.u) }

    #[inline]
    pub unsafe fn has_even_significand_bits(self) -> bool { ieee754_binary_traits::has_even_significand_bits(self.u) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct float_bits {
    pub u: usize,
}

impl float_bits {
    #[inline]
    pub unsafe fn new(bit_pattern: usize) -> Self { Self { u: bit_pattern } }

    /// Extract exponent bits from a bit pattern.
    /// The result must be aligned to the LSB so that there is no additional zero paddings
    /// on the right. This function does not do bias adjustment.
    #[inline]
    pub unsafe fn extract_exponent_bits(self) -> i32 { ieee754_binary_traits::extract_exponent_bits(self.u) }

    /// Remove the exponent bits and extract significand bits together with the sign bit.
    #[inline]
    pub unsafe fn remove_exponent_bits(self) -> signed_significand_bits {
        signed_significand_bits::new(ieee754_binary_traits::remove_exponent_bits(self.u))
    }
}

#[inline]
pub unsafe fn make_float_bits(x: f64) -> float_bits {
    float_bits::new(default_float_bit_carrier_conversion_traits::float_to_carrier(x))
}

//
// Bit operation intrinsics.

/// Most compilers should be able to optimize this into the ROR instruction.
/// n is assumed to be at most of bit_width bits.
#[inline]
pub unsafe fn rotr(n: usize, mut r: u32) -> usize {
    r &= (64usize - 1) as u32;
    n.wrapping_shr(r) | n.wrapping_shl((64usize.wrapping_sub(r as usize) & (64 - 1)) as u32)
}

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uint128 {
    pub high: usize,
    pub low: usize,
}

impl Uint128 {
    #[inline]
    pub unsafe fn new(high: usize, low: usize) -> Self { Self { high, low } }

    #[inline]
    pub unsafe fn high(self) -> usize { self.high }

    #[inline]
    pub unsafe fn low(self) -> usize { self.low }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, n: usize) -> *mut Self {
        let generic_impl = move || {
            let sum = (*this).low.wrapping_add(n) & 0xffffffffffffffff;
            (*this).high = (*this).high.wrapping_add(if sum < (*this).low { 1i32 } else { 0i32 } as usize);
            (*this).low = sum;
        };
        // To suppress warning.
        // See https://github.com/fmtlib/fmt/pull/2985.

        let mut carry: usize = 0;
        (*this).low = rt::addc((*this).low, n, 0usize, &raw mut carry);
        (*this).high = rt::addc((*this).high, 0usize, carry, &raw mut carry);
        this
    }
}

#[inline]
pub unsafe fn umul64(x: u32, y: u32) -> usize { x as usize * y as usize }

#[inline]
pub unsafe fn umul128(x: usize, y: usize) -> Uint128 {
    let generic_impl = move || -> Uint128 {
        let a = (x >> 32) as u32;
        let b = x as u32;
        let c = (y >> 32) as u32;
        let d = y as u32;
        let ac = umul64(a, c);
        let bc = umul64(b, c);
        let ad = umul64(a, d);
        let bd = umul64(b, d);
        let intermediate = (bd >> 32) + ad as u32 as usize + bc as u32 as usize;
        Uint128::new(
            ac.wrapping_add(intermediate >> 32).wrapping_add(ad >> 32).wrapping_add(bc >> 32),
            (intermediate << 32).wrapping_add(bd as u32 as usize),
        )
    };
    // To silence warning.
    let result = (x as u128).wrapping_mul(y as u128);
    Uint128::new((result >> 64) as usize, result as usize)
}

#[inline]
pub unsafe fn umul128_upper64(x: usize, y: usize) -> usize {
    let generic_impl = move || -> usize {
        let a = (x >> 32) as u32;
        let b = x as u32;
        let c = (y >> 32) as u32;
        let d = y as u32;
        let ac = umul64(a, c);
        let bc = umul64(b, c);
        let ad = umul64(a, d);
        let bd = umul64(b, d);
        let intermediate = (bd >> 32) + ad as u32 as usize + bc as u32 as usize;
        ac.wrapping_add(intermediate >> 32).wrapping_add(ad >> 32).wrapping_add(bc >> 32)
    };
    // To silence warning.
    let result = (x as u128).wrapping_mul(y as u128);
    (result >> 64) as usize
}

#[inline]
pub unsafe fn umul192_upper128(x: usize, y: Uint128) -> Uint128 {
    let mut r = umul128(x, y.high());
    Uint128::add_assign(&raw mut r, umul128_upper64(x, y.low()));
    r
}

#[inline]
pub unsafe fn umul192_lower128(x: usize, y: Uint128) -> Uint128 {
    let high = x.wrapping_mul(y.high());
    let high_low = umul128(x, y.low());
    Uint128::new(high.wrapping_add(high_low.high()) & 0xffffffffffffffff, high_low.low())
}

/// Specialization for the case when the given tier covers the requested range of input.
/// In this case, do the computation with the given magic numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct compute_impl_2<const MIN_EXPONENT: i32, const MAX_EXPONENT: i32> {
    pub _empty: u8,
}

impl compute_impl_2<{ -1074 }, 971> {
    #[inline]
    pub unsafe fn compute<const N: isize, const M: isize, const K: usize>(e: i32) -> i32 {
        // The sign is irrelevant for the mathematical validity of the formula, but
        // assuming positivity makes the overflow analysis simpler.
        (e as isize).wrapping_mul(N).wrapping_sub(M).wrapping_shr(K as u32) as i32
    }
}

impl compute_impl_2<{ -292 }, 326> {
    #[inline]
    pub unsafe fn compute(e: i32) -> isize {
        // The sign is irrelevant for the mathematical validity of the formula, but
        // assuming positivity makes the overflow analysis simpler.
        (e as isize)
            .wrapping_mul(floor_log2_pow10_info::MULTIPLY)
            .wrapping_sub(floor_log2_pow10_info::SUBTRACT)
            .wrapping_shr(floor_log2_pow10_info::SHIFT as u32)
    }
}

impl<const N: isize, const M: isize, const K: usize> Compute<i32, N, M, K, (), 0, 0, 0, (), 0, 0, 0>
    for compute_impl_2<{ -1074 }, 971>
{
    #[inline(always)]
    unsafe fn compute(e: i32) -> i32 { compute_impl_2::<{ -1074 }, 971>::compute::<N, M, K>(e) }
}

rt::forward!(compute_impl_2<{ -292 }, 326> as Compute<isize, 0, 0, 0, (), 0, 0, 0, (), 0, 0, 0>: compute(e: i32) -> isize = Self::compute);

/// Specialization for the case when the given tier does not cover the requested range of
/// input. In this case, delegate the computation to the next tier. If the next tier does
/// not exist, then the compilation must fail.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct compute_impl<const MIN_EXPONENT: i32, const MAX_EXPONENT: i32, const CURRENT_TIER: usize = 0> {
    pub _empty: u8,
}

impl<const MIN_EXPONENT: i32, const MAX_EXPONENT: i32, const CURRENT_TIER: usize>
    compute_impl<MIN_EXPONENT, MAX_EXPONENT, CURRENT_TIER>
{
    #[inline]
    pub unsafe fn compute<
        ReturnType: Copy,
        T: Copy,
        const N: isize,
        const M: isize,
        const K: usize,
        const L: isize,
        const N2: isize,
        const N2_2: usize,
        U: Copy,
        const N2_3: isize,
        const N2_4: isize,
        const N2_5: usize,
    >(
        e: i32,
    ) -> ReturnType
    where
        T: Compute<ReturnType, L, N2, N2_2, U, N2_3, N2_4, N2_5, (), 0, 0, 0>,
    {
        <T as Compute<ReturnType, L, N2, N2_2, U, N2_3, N2_4, N2_5, (), 0, 0, 0>>::compute(e)
    }
}

pub trait Compute<
    ReturnType,
    const N: isize,
    const M: isize,
    const K: usize,
    T,
    const L: isize,
    const N2: isize,
    const N2_2: usize,
    U,
    const N2_3: isize,
    const N2_4: isize,
    const N2_5: usize,
>: Sized
{
    unsafe fn compute(e: i32) -> ReturnType;
}

impl<
    ReturnType: Copy,
    const MIN_EXPONENT: i32,
    const MAX_EXPONENT: i32,
    const CURRENT_TIER: usize,
    T: Copy,
    const N: isize,
    const M: isize,
    const K: usize,
    const L: isize,
    const N2: isize,
    const N2_2: usize,
    U: Copy,
    const N2_3: isize,
    const N2_4: isize,
    const N2_5: usize,
> Compute<ReturnType, N, M, K, T, L, N2, N2_2, U, N2_3, N2_4, N2_5>
    for compute_impl<MIN_EXPONENT, MAX_EXPONENT, CURRENT_TIER>
where
    T: Compute<ReturnType, L, N2, N2_2, U, N2_3, N2_4, N2_5, (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn compute(e: i32) -> ReturnType {
        compute_impl::<MIN_EXPONENT, MAX_EXPONENT, CURRENT_TIER>::compute::<
            ReturnType,
            T,
            N,
            M,
            K,
            L,
            N2,
            N2_2,
            U,
            N2_3,
            N2_4,
            N2_5,
        >(e)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log10_pow2_info {
    pub _empty: u8,
}

impl floor_log10_pow2_info {
    pub const MULTIPLY: isize = 315653;

    pub const SUBTRACT: isize = 0;

    pub const SHIFT: usize = 20;
}

#[inline]
pub unsafe fn floor_log10_pow2(e: i32) -> i32 {
    <compute_impl<{ -1074 }, 971>>::compute::<
        _,
        compute_impl<{ -1074 }, 971, 1>,
        0,
        0,
        0,
        { floor_log10_pow2_info::MULTIPLY },
        { floor_log10_pow2_info::SUBTRACT },
        { floor_log10_pow2_info::SHIFT },
        compute_impl_2<{ -1074 }, 971>,
        { floor_log10_pow2_info::MULTIPLY },
        { floor_log10_pow2_info::SUBTRACT },
        { floor_log10_pow2_info::SHIFT },
    >(e)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log2_pow10_info {
    pub _empty: u8,
}

impl floor_log2_pow10_info {
    pub const MULTIPLY: isize = 1741647;

    pub const SUBTRACT: isize = 0;

    pub const SHIFT: usize = 19;
}

#[inline]
pub unsafe fn floor_log2_pow10(e: i32) -> isize {
    <compute_impl<{ -292 }, 326>>::compute::<
        _,
        compute_impl<{ -292 }, 326, 1>,
        0,
        0,
        0,
        0,
        0,
        0,
        compute_impl_2<{ -292 }, 326>,
        0,
        0,
        0,
    >(e)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log10_pow2_minus_log10_4_over_3_info {
    pub _empty: u8,
}

impl floor_log10_pow2_minus_log10_4_over_3_info {
    pub const MULTIPLY: isize = 631305;

    pub const SUBTRACT: isize = 261663;

    pub const SHIFT: usize = 21;
}

#[inline]
pub unsafe fn floor_log10_pow2_minus_log10_4_over_3(e: i32) -> i32 {
    <compute_impl<{ -1074 }, 971>>::compute::<
        _,
        compute_impl<{ -1074 }, 971, 1>,
        0,
        0,
        0,
        { floor_log10_pow2_minus_log10_4_over_3_info::MULTIPLY },
        { floor_log10_pow2_minus_log10_4_over_3_info::SUBTRACT },
        { floor_log10_pow2_minus_log10_4_over_3_info::SHIFT },
        compute_impl_2<{ -1074 }, 971>,
        { floor_log10_pow2_minus_log10_4_over_3_info::MULTIPLY },
        { floor_log10_pow2_minus_log10_4_over_3_info::SUBTRACT },
        { floor_log10_pow2_minus_log10_4_over_3_info::SHIFT },
    >(e)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log5_pow2_info {
    pub _empty: u8,
}

impl floor_log5_pow2_info {
    pub const MULTIPLY: isize = 225799;

    pub const SUBTRACT: isize = 0;

    pub const SHIFT: usize = 19;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log5_pow2_minus_log5_3_info {
    pub _empty: u8,
}

impl floor_log5_pow2_minus_log5_3_info {
    pub const MULTIPLY: isize = 451597;

    pub const SUBTRACT: isize = 715764;

    pub const SHIFT: usize = 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct divide_by_pow10_info {
    pub _empty: u8,
}

impl divide_by_pow10_info {
    pub const MAGIC_NUMBER: usize = 656;

    pub const SHIFT_AMOUNT: i32 = 16;
}

#[inline]
pub unsafe fn check_divisibility_and_divide_by_pow10(n: *mut usize) -> bool {
    // Make sure the computation for max_n does not overflow.
    let prod = (*n).wrapping_mul(divide_by_pow10_info::MAGIC_NUMBER);
    let mask: usize = (1 << divide_by_pow10_info::SHIFT_AMOUNT) - 1;
    let result = (prod & mask) < divide_by_pow10_info::MAGIC_NUMBER;
    *n = prod.wrapping_shr(divide_by_pow10_info::SHIFT_AMOUNT as u32);
    result
}

/// Compute floor(n / 10^N) for small N.
/// Precondition: n <= n_max
#[inline]
pub unsafe fn divide_by_pow10_1(n: usize) -> usize {
    // Specialize for 32-bit division by 10.
    // Without the bound on n_max (which compilers these days never leverage), the
    // minimum needed amount of shift is larger than 32. Hence, this may generate better
    // code for 32-bit or smaller architectures. Even for 64-bit architectures, it seems
    // compilers tend to generate mov + mul instead of a single imul for an unknown
    // reason if we just write n / 10.
    // Specialize for 64-bit division by 10.
    // Without the bound on n_max (which compilers these days never leverage), the
    // minimum needed amount of shift is larger than 64.
    // Specialize for 32-bit division by 100.
    // It seems compilers tend to generate mov + mul instead of a single imul for an
    // unknown reason if we just write n / 100.
    umul128_upper64(n, 1844674407370955162)
}

#[inline]
pub unsafe fn divide_by_pow10_3(n: usize) -> usize {
    // Specialize for 32-bit division by 10.
    // Without the bound on n_max (which compilers these days never leverage), the
    // minimum needed amount of shift is larger than 32. Hence, this may generate better
    // code for 32-bit or smaller architectures. Even for 64-bit architectures, it seems
    // compilers tend to generate mov + mul instead of a single imul for an unknown
    // reason if we just write n / 10.
    // Specialize for 64-bit division by 10.
    // Without the bound on n_max (which compilers these days never leverage), the
    // minimum needed amount of shift is larger than 64.
    // Specialize for 32-bit division by 100.
    // It seems compilers tend to generate mov + mul instead of a single imul for an
    // unknown reason if we just write n / 100.
    // Specialize for 64-bit division by 1000.
    // Without the bound on n_max (which compilers these days never leverage), the
    // smallest magic number for this computation does not fit into 64-bits.
    umul128_upper64(n, 4722366482869645214) >> 8
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecimalFpNoIsSigned {
    pub significand: usize,
    pub exponent: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DecimalFpIsSigned {
    pub significand: usize,
    pub exponent: i32,
    pub is_negative: bool,
}

#[inline]
pub unsafe fn add_sign_to_unsigned_decimal_fp(is_negative: bool, r: DecimalFpNoIsSigned) -> DecimalFpIsSigned {
    DecimalFpIsSigned { significand: r.significand, exponent: r.exponent, is_negative }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cache_holder {
    pub _empty: u8,
}

impl cache_holder {
    pub const MIN_K: i32 = -292;
}

pub static CACHE_HOLDER_CACHE: rt::Const<array> = rt::Const::new(array {
    data: [
        Uint128 { high: 18408377700990114895, low: 2731688931043774331 },
        Uint128 { high: 11505236063118821809, low: 8624834609543440813 },
        Uint128 { high: 14381545078898527261, low: 15392729280356688920 },
        Uint128 { high: 17976931348623159077, low: 5405853545163697438 },
        Uint128 { high: 11235582092889474423, low: 5684501474941004851 },
        Uint128 { high: 14044477616111843029, low: 2493940825248868160 },
        Uint128 { high: 17555597020139803786, low: 7729112049988473104 },
        Uint128 { high: 10972248137587377366, low: 9442381049670183594 },
        Uint128 { high: 13715310171984221708, low: 2579604275232953684 },
        Uint128 { high: 17144137714980277135, low: 3224505344041192105 },
        Uint128 { high: 10715086071862673209, low: 8932844867666826922 },
        Uint128 { high: 13393857589828341511, low: 15777742103010921556 },
        Uint128 { high: 16742321987285426889, low: 15110491610336264041 },
        Uint128 { high: 10463951242053391806, low: 2526528228819083170 },
        Uint128 { high: 13079939052566739757, low: 12381532322878629771 },
        Uint128 { high: 16349923815708424697, low: 1641857348316123501 },
        Uint128 { high: 10218702384817765435, low: 12555375888766046948 },
        Uint128 { high: 12773377981022206794, low: 11082533842530170781 },
        Uint128 { high: 15966722476277758493, low: 4629795266307937668 },
        Uint128 { high: 9979201547673599058, low: 5199465050656154995 },
        Uint128 { high: 12474001934591998822, low: 15722703350174969552 },
        Uint128 { high: 15592502418239998528, low: 10430007150863936131 },
        Uint128 { high: 9745314011399999080, low: 6518754469289960082 },
        Uint128 { high: 12181642514249998850, low: 8148443086612450103 },
        Uint128 { high: 15227053142812498563, low: 962181821410786820 },
        Uint128 { high: 9516908214257811601, low: 16742264702877599427 },
        Uint128 { high: 11896135267822264502, low: 7092772823314835571 },
        Uint128 { high: 14870169084777830627, low: 18089338065998320272 },
        Uint128 { high: 9293855677986144142, low: 8999993282035256218 },
        Uint128 { high: 11617319597482680178, low: 2026619565689294465 },
        Uint128 { high: 14521649496853350222, low: 11756646493966393889 },
        Uint128 { high: 18152061871066687778, low: 5472436080603216553 },
        Uint128 { high: 11345038669416679861, low: 8031958568804398250 },
        Uint128 { high: 14181298336770849826, low: 14651634229432885716 },
        Uint128 { high: 17726622920963562283, low: 9091170749936331337 },
        Uint128 { high: 11079139325602226427, low: 3376138709496513134 },
        Uint128 { high: 13848924157002783033, low: 18055231442152805129 },
        Uint128 { high: 17311155196253478792, low: 8733981247408842699 },
        Uint128 { high: 10819471997658424245, low: 5458738279630526687 },
        Uint128 { high: 13524339997073030306, low: 11435108867965546263 },
        Uint128 { high: 16905424996341287883, low: 5070514048102157021 },
        Uint128 { high: 10565890622713304927, low: 863228270850154186 },
        Uint128 { high: 13207363278391631158, low: 14914093393844856444 },
        Uint128 { high: 16509204097989538948, low: 9419244705451294747 },
        Uint128 { high: 10318252561243461842, low: 15110399977761835025 },
        Uint128 { high: 12897815701554327303, low: 9664627935347517974 },
        Uint128 { high: 16122269626942909129, low: 7469098900757009563 },
        Uint128 { high: 10076418516839318205, low: 16197401859041600737 },
        Uint128 { high: 12595523146049147757, low: 6411694268519837209 },
        Uint128 { high: 15744403932561434696, low: 12626303854077184415 },
        Uint128 { high: 9840252457850896685, low: 7891439908798240260 },
        Uint128 { high: 12300315572313620856, low: 14475985904425188228 },
        Uint128 { high: 15375394465392026070, low: 18094982380531485285 },
        Uint128 { high: 9609621540870016294, low: 6697677969404790400 },
        Uint128 { high: 12012026926087520367, low: 17595469498610763807 },
        Uint128 { high: 15015033657609400459, low: 17382650854836066855 },
        Uint128 { high: 9384396036005875287, low: 8558313775058847833 },
        Uint128 { high: 11730495045007344109, low: 6086206200396171887 },
        Uint128 { high: 14663118806259180136, low: 12219443768922602762 },
        Uint128 { high: 18328898507823975170, low: 15274304711153253453 },
        Uint128 { high: 11455561567389984481, low: 14158126462898171312 },
        Uint128 { high: 14319451959237480602, low: 3862600023340550428 },
        Uint128 { high: 17899314949046850752, low: 14051622066030463843 },
        Uint128 { high: 11187071843154281720, low: 8782263791269039902 },
        Uint128 { high: 13983839803942852150, low: 10977829739086299877 },
        Uint128 { high: 17479799754928565188, low: 4498915137003099038 },
        Uint128 { high: 10924874846830353242, low: 12035193997481712707 },
        Uint128 { high: 13656093558537941553, low: 5820620459997365076 },
        Uint128 { high: 17070116948172426941, low: 11887461593424094249 },
        Uint128 { high: 10668823092607766838, low: 9735506505103752858 },
        Uint128 { high: 13336028865759708548, low: 2946011094524915264 },
        Uint128 { high: 16670036082199635685, low: 3682513868156144080 },
        Uint128 { high: 10418772551374772303, low: 4607414176811284002 },
        Uint128 { high: 13023465689218465379, low: 1147581702586717098 },
        Uint128 { high: 16279332111523081723, low: 15269535183515560085 },
        Uint128 { high: 10174582569701926077, low: 7237616480483531101 },
        Uint128 { high: 12718228212127407596, low: 13658706619031801780 },
        Uint128 { high: 15897785265159259495, low: 17073383273789752225 },
        Uint128 { high: 9936115790724537184, low: 17588393573759676997 },
        Uint128 { high: 12420144738405671481, low: 3538747893490044630 },
        Uint128 { high: 15525180923007089351, low: 9035120885289943692 },
        Uint128 { high: 9703238076879430844, low: 12564479580947296664 },
        Uint128 { high: 12129047596099288555, low: 15705599476184120829 },
        Uint128 { high: 15161309495124110694, low: 15020313326802763132 },
        Uint128 { high: 9475818434452569184, low: 4776009810824339054 },
        Uint128 { high: 11844773043065711480, low: 5970012263530423817 },
        Uint128 { high: 14805966303832139350, low: 7462515329413029772 },
        Uint128 { high: 9253728939895087094, low: 52386062455755703 },
        Uint128 { high: 11567161174868858867, low: 9288854614924470437 },
        Uint128 { high: 14458951468586073584, low: 6999382250228200142 },
        Uint128 { high: 18073689335732591980, low: 8749227812785250178 },
        Uint128 { high: 11296055834832869987, low: 14691639419845557169 },
        Uint128 { high: 14120069793541087484, low: 13752863256379558557 },
        Uint128 { high: 17650087241926359355, low: 17191079070474448197 },
        Uint128 { high: 11031304526203974597, low: 8438581409832836171 },
        Uint128 { high: 13789130657754968246, low: 15159912780718433118 },
        Uint128 { high: 17236413322193710308, low: 9726518939043265589 },
        Uint128 { high: 10772758326371068942, low: 15302446373756816801 },
        Uint128 { high: 13465947907963836178, low: 9904685930341245194 },
        Uint128 { high: 16832434884954795223, low: 3157485376071780684 },
        Uint128 { high: 10520271803096747014, low: 8890957387685944784 },
        Uint128 { high: 13150339753870933768, low: 1890324697752655171 },
        Uint128 { high: 16437924692338667210, low: 2362905872190818964 },
        Uint128 { high: 10273702932711667006, low: 6088502188546649757 },
        Uint128 { high: 12842128665889583757, low: 16833999772538088004 },
        Uint128 { high: 16052660832361979697, low: 7207441660390446293 },
        Uint128 { high: 10032913020226237310, low: 16033866083812498693 },
        Uint128 { high: 12541141275282796638, low: 10818960567910847558 },
        Uint128 { high: 15676426594103495798, low: 4300328673033783640 },
        Uint128 { high: 9797766621314684873, low: 16522763475928278487 },
        Uint128 { high: 12247208276643356092, low: 6818396289628184397 },
        Uint128 { high: 15309010345804195115, low: 8522995362035230496 },
        Uint128 { high: 9568131466127621947, low: 3021029092058325108 },
        Uint128 { high: 11960164332659527433, low: 17611344420355070097 },
        Uint128 { high: 14950205415824409292, low: 8179122470161673909 },
        Uint128 { high: 9343878384890255807, low: 14335323580705822001 },
        Uint128 { high: 11679847981112819759, low: 13307468457454889597 },
        Uint128 { high: 14599809976391024699, low: 12022649553391224093 },
        Uint128 { high: 18249762470488780874, low: 10416625923311642212 },
        Uint128 { high: 11406101544055488046, low: 11122077220497164287 },
        Uint128 { high: 14257626930069360058, low: 4679224488766679550 },
        Uint128 { high: 17822033662586700072, low: 15072402647813125245 },
        Uint128 { high: 11138771039116687545, low: 9420251654883203279 },
        Uint128 { high: 13923463798895859431, low: 16387000587031392002 },
        Uint128 { high: 17404329748619824289, low: 15872064715361852098 },
        Uint128 { high: 10877706092887390181, low: 3002511419460075706 },
        Uint128 { high: 13597132616109237726, low: 8364825292752482536 },
        Uint128 { high: 16996415770136547158, low: 1232659579085827362 },
        Uint128 { high: 10622759856335341973, low: 14605470292210805813 },
        Uint128 { high: 13278449820419177467, low: 4421779809981343555 },
        Uint128 { high: 16598062275523971834, low: 915538744049291539 },
        Uint128 { high: 10373788922202482396, low: 5183897733458195116 },
        Uint128 { high: 12967236152753102995, low: 6479872166822743895 },
        Uint128 { high: 16209045190941378744, low: 3488154190101041965 },
        Uint128 { high: 10130653244338361715, low: 2180096368813151228 },
        Uint128 { high: 12663316555422952143, low: 16560178516298602747 },
        Uint128 { high: 15829145694278690179, low: 16088537126945865530 },
        Uint128 { high: 9893216058924181362, low: 7749492695127472004 },
        Uint128 { high: 12366520073655226703, low: 463493832054564197 },
        Uint128 { high: 15458150092069033378, low: 14414425345350368958 },
        Uint128 { high: 9661343807543145861, low: 13620701859271368503 },
        Uint128 { high: 12076679759428932327, low: 3190819268807046917 },
        Uint128 { high: 15095849699286165408, low: 17823582141290972358 },
        Uint128 { high: 9434906062053853380, low: 11139738838306857724 },
        Uint128 { high: 11793632577567316725, low: 13924673547883572155 },
        Uint128 { high: 14742040721959145907, low: 3570783879572301481 },
        Uint128 { high: 18427550902448932383, low: 18298537904747540563 },
        Uint128 { high: 11517219314030582739, low: 18354115218108294708 },
        Uint128 { high: 14396524142538228424, low: 18330958004207980481 },
        Uint128 { high: 17995655178172785531, low: 4466953431550423985 },
        Uint128 { high: 11247284486357990957, low: 486002885505321039 },
        Uint128 { high: 14059105607947488696, low: 5219189625309039203 },
        Uint128 { high: 17573882009934360870, low: 6523987031636299003 },
        Uint128 { high: 10983676256208975543, low: 17912549950054850589 },
        Uint128 { high: 13729595320261219429, low: 17779001419141175332 },
        Uint128 { high: 17161994150326524287, low: 8388693718644305453 },
        Uint128 { high: 10726246343954077679, low: 12160462601793772765 },
        Uint128 { high: 13407807929942597099, low: 10588892233814828052 },
        Uint128 { high: 16759759912428246374, low: 8624429273841147160 },
        Uint128 { high: 10474849945267653984, low: 778582277723329071 },
        Uint128 { high: 13093562431584567480, low: 973227847154161339 },
        Uint128 { high: 16366953039480709350, low: 1216534808942701674 },
        Uint128 { high: 10229345649675443343, low: 14595392310871352258 },
        Uint128 { high: 12786682062094304179, low: 13632554370161802419 },
        Uint128 { high: 15983352577617880224, low: 12429006944274865119 },
        Uint128 { high: 9989595361011175140, low: 7768129340171790700 },
        Uint128 { high: 12486994201263968925, low: 9710161675214738375 },
        Uint128 { high: 15608742751579961156, low: 16749388112445810872 },
        Uint128 { high: 9755464219737475723, low: 1244995533423855987 },
        Uint128 { high: 12194330274671844653, low: 15391302472061983696 },
        Uint128 { high: 15242912843339805817, low: 5404070034795315908 },
        Uint128 { high: 9526820527087378635, low: 14906758817815542203 },
        Uint128 { high: 11908525658859223294, low: 14021762503842039849 },
        Uint128 { high: 14885657073574029118, low: 8303831092947774003 },
        Uint128 { high: 9303535670983768199, low: 578208414664970848 },
        Uint128 { high: 11629419588729710248, low: 14557818573613377272 },
        Uint128 { high: 14536774485912137810, low: 18197273217016721590 },
        Uint128 { high: 18170968107390172263, low: 13523219484416126179 },
        Uint128 { high: 11356855067118857664, low: 15369541205401160718 },
        Uint128 { high: 14196068833898572081, low: 765182433041899282 },
        Uint128 { high: 17745086042373215101, low: 5568164059729762006 },
        Uint128 { high: 11090678776483259438, low: 5785945546544795206 },
        Uint128 { high: 13863348470604074297, low: 16455803970035769815 },
        Uint128 { high: 17329185588255092872, low: 6734696907262548557 },
        Uint128 { high: 10830740992659433045, low: 4209185567039092848 },
        Uint128 { high: 13538426240824291306, low: 9873167977226253964 },
        Uint128 { high: 16923032801030364133, low: 3118087934678041647 },
        Uint128 { high: 10576895500643977583, low: 4254647968387469982 },
        Uint128 { high: 13221119375804971979, low: 706623942056949573 },
        Uint128 { high: 16526399219756214973, low: 14718337982853350678 },
        Uint128 { high: 10328999512347634358, low: 11504804248497038126 },
        Uint128 { high: 12911249390434542948, low: 5157633273766521850 },
        Uint128 { high: 16139061738043178685, low: 6447041592208152312 },
        Uint128 { high: 10086913586276986678, low: 6335244004343789147 },
        Uint128 { high: 12608641982846233347, low: 17142427042284512242 },
        Uint128 { high: 15760802478557791684, low: 16816347784428252398 },
        Uint128 { high: 9850501549098619803, low: 1286845328412881941 },
        Uint128 { high: 12313126936373274753, low: 15443614715798266138 },
        Uint128 { high: 15391408670466593442, low: 5469460339465668960 },
        Uint128 { high: 9619630419041620901, low: 8030098730593431004 },
        Uint128 { high: 12024538023802026126, low: 14649309431669176659 },
        Uint128 { high: 15030672529752532658, low: 9088264752731695016 },
        Uint128 { high: 9394170331095332911, low: 10291851488884697289 },
        Uint128 { high: 11742712913869166139, low: 8253128342678483707 },
        Uint128 { high: 14678391142336457674, low: 5704724409920716730 },
        Uint128 { high: 18347988927920572092, low: 16354277549255671721 },
        Uint128 { high: 11467493079950357558, low: 998051431430019018 },
        Uint128 { high: 14334366349937946947, low: 10470936326142299580 },
        Uint128 { high: 17917957937422433684, low: 8476984389250486571 },
        Uint128 { high: 11198723710889021052, low: 14521487280136329915 },
        Uint128 { high: 13998404638611276315, low: 18151859100170412393 },
        Uint128 { high: 17498005798264095394, low: 18078137856785627588 },
        Uint128 { high: 10936253623915059621, low: 15910522178918405147 },
        Uint128 { high: 13670317029893824527, low: 6053094668365842721 },
        Uint128 { high: 17087896287367280659, low: 2954682317029915497 },
        Uint128 { high: 10679935179604550411, low: 17987577512639554850 },
        Uint128 { high: 13349918974505688014, low: 17872785872372055658 },
        Uint128 { high: 16687398718132110018, low: 13117610303610293765 },
        Uint128 { high: 10429624198832568761, low: 12810192458183821507 },
        Uint128 { high: 13037030248540710952, low: 2177682517447613172 },
        Uint128 { high: 16296287810675888690, low: 2722103146809516465 },
        Uint128 { high: 10185179881672430431, low: 6313000485183335695 },
        Uint128 { high: 12731474852090538039, low: 3279564588051781714 },
        Uint128 { high: 15914343565113172548, low: 17934513790346890854 },
        Uint128 { high: 9946464728195732843, low: 1985699082112030976 },
        Uint128 { high: 12433080910244666053, low: 16317181907922202432 },
        Uint128 { high: 15541351137805832567, low: 6561419329620589328 },
        Uint128 { high: 9713344461128645354, low: 11018416108653950186 },
        Uint128 { high: 12141680576410806693, low: 4549648098962661925 },
        Uint128 { high: 15177100720513508366, low: 10298746142130715310 },
        Uint128 { high: 9485687950320942729, low: 1825030320404309165 },
        Uint128 { high: 11857109937901178411, low: 6892973918932774360 },
        Uint128 { high: 14821387422376473014, low: 4004531380238580046 },
        Uint128 { high: 9263367138985295633, low: 16337890167931276241 },
        Uint128 { high: 11579208923731619542, low: 6587304654631931589 },
        Uint128 { high: 14474011154664524427, low: 17457502855144690294 },
        Uint128 { high: 18092513943330655534, low: 17210192550503474963 },
        Uint128 { high: 11307821214581659709, low: 6144684325637283948 },
        Uint128 { high: 14134776518227074636, low: 12292541425473992839 },
        Uint128 { high: 17668470647783843295, low: 15365676781842491049 },
        Uint128 { high: 11042794154864902059, low: 16521077016292638762 },
        Uint128 { high: 13803492693581127574, low: 16039660251938410548 },
        Uint128 { high: 17254365866976409468, low: 10826203278068237377 },
        Uint128 { high: 10783978666860255917, low: 15989749085647424169 },
        Uint128 { high: 13479973333575319897, low: 6152128301777116499 },
        Uint128 { high: 16849966666969149871, low: 12301846395648783527 },
        Uint128 { high: 10531229166855718669, low: 14606183024921571561 },
        Uint128 { high: 13164036458569648337, low: 4422670725869800739 },
        Uint128 { high: 16455045573212060421, low: 10140024425764638827 },
        Uint128 { high: 10284403483257537763, low: 8643358275316593219 },
        Uint128 { high: 12855504354071922204, low: 6192511825718353620 },
        Uint128 { high: 16069380442589902755, low: 7740639782147942025 },
        Uint128 { high: 10043362776618689222, low: 2532056854628769814 },
        Uint128 { high: 12554203470773361527, low: 12388443105140738075 },
        Uint128 { high: 15692754338466701909, low: 10873867862998534690 },
        Uint128 { high: 9807971461541688693, low: 9102010423587778133 },
        Uint128 { high: 12259964326927110866, low: 15989199047912110570 },
        Uint128 { high: 15324955408658888583, low: 10763126773035362405 },
        Uint128 { high: 9578097130411805364, low: 13644483260788183359 },
        Uint128 { high: 11972621413014756705, low: 17055604075985229199 },
        Uint128 { high: 14965776766268445882, low: 7484447039699372787 },
        Uint128 { high: 9353610478917778676, low: 9289465418239495896 },
        Uint128 { high: 11692013098647223345, low: 11611831772799369870 },
        Uint128 { high: 14615016373309029182, low: 679731660717048625 },
        Uint128 { high: 18268770466636286477, low: 10073036612751086589 },
        Uint128 { high: 11417981541647679048, low: 8601490892183123070 },
        Uint128 { high: 14272476927059598810, low: 10751863615228903838 },
        Uint128 { high: 17840596158824498513, low: 4216457482181353989 },
        Uint128 { high: 11150372599265311570, low: 14164500972431816003 },
        Uint128 { high: 13937965749081639463, low: 8482254178684994196 },
        Uint128 { high: 17422457186352049329, low: 5991131704928854841 },
        Uint128 { high: 10889035741470030830, low: 15273672361649004036 },
        Uint128 { high: 13611294676837538538, low: 9868718415206479237 },
        Uint128 { high: 17014118346046923173, low: 3112525982153323238 },
        Uint128 { high: 10633823966279326983, low: 4251171748059520976 },
        Uint128 { high: 13292279957849158729, low: 702278666647013315 },
        Uint128 { high: 16615349947311448411, low: 5489534351736154548 },
        Uint128 { high: 10384593717069655257, low: 1125115960621402641 },
        Uint128 { high: 12980742146337069071, low: 6018080969204141205 },
        Uint128 { high: 16225927682921336339, low: 2910915193077788602 },
        Uint128 { high: 10141204801825835211, low: 17960223060169475540 },
        Uint128 { high: 12676506002282294014, low: 17838592806784456521 },
        Uint128 { high: 15845632502852867518, low: 13074868971625794844 },
        Uint128 { high: 9903520314283042199, low: 3560107088838733873 },
        Uint128 { high: 12379400392853802748, low: 18285191916330581054 },
        Uint128 { high: 15474250491067253436, low: 4409745821703674701 },
        Uint128 { high: 9671406556917033397, low: 11979463175419572496 },
        Uint128 { high: 12089258196146291747, low: 1139270913992301908 },
        Uint128 { high: 15111572745182864683, low: 15259146697772541097 },
        Uint128 { high: 9444732965739290427, low: 7231123676894144234 },
        Uint128 { high: 11805916207174113034, low: 4427218577690292388 },
        Uint128 { high: 14757395258967641292, low: 14757395258967641293 },
        Uint128 { high: 9223372036854775808, low: 0 },
        Uint128 { high: 11529215046068469760, low: 0 },
        Uint128 { high: 14411518807585587200, low: 0 },
        Uint128 { high: 18014398509481984000, low: 0 },
        Uint128 { high: 11258999068426240000, low: 0 },
        Uint128 { high: 14073748835532800000, low: 0 },
        Uint128 { high: 17592186044416000000, low: 0 },
        Uint128 { high: 10995116277760000000, low: 0 },
        Uint128 { high: 13743895347200000000, low: 0 },
        Uint128 { high: 17179869184000000000, low: 0 },
        Uint128 { high: 10737418240000000000, low: 0 },
        Uint128 { high: 13421772800000000000, low: 0 },
        Uint128 { high: 16777216000000000000, low: 0 },
        Uint128 { high: 10485760000000000000, low: 0 },
        Uint128 { high: 13107200000000000000, low: 0 },
        Uint128 { high: 16384000000000000000, low: 0 },
        Uint128 { high: 10240000000000000000, low: 0 },
        Uint128 { high: 12800000000000000000, low: 0 },
        Uint128 { high: 16000000000000000000, low: 0 },
        Uint128 { high: 10000000000000000000, low: 0 },
        Uint128 { high: 12500000000000000000, low: 0 },
        Uint128 { high: 15625000000000000000, low: 0 },
        Uint128 { high: 9765625000000000000, low: 0 },
        Uint128 { high: 12207031250000000000, low: 0 },
        Uint128 { high: 15258789062500000000, low: 0 },
        Uint128 { high: 9536743164062500000, low: 0 },
        Uint128 { high: 11920928955078125000, low: 0 },
        Uint128 { high: 14901161193847656250, low: 0 },
        Uint128 { high: 9313225746154785156, low: 4611686018427387904 },
        Uint128 { high: 11641532182693481445, low: 5764607523034234880 },
        Uint128 { high: 14551915228366851806, low: 11817445422220181504 },
        Uint128 { high: 18189894035458564758, low: 5548434740920451072 },
        Uint128 { high: 11368683772161602973, low: 17302829768357445632 },
        Uint128 { high: 14210854715202003717, low: 7793479155164643328 },
        Uint128 { high: 17763568394002504646, low: 14353534962383192064 },
        Uint128 { high: 11102230246251565404, low: 4359273333062107136 },
        Uint128 { high: 13877787807814456755, low: 5449091666327633920 },
        Uint128 { high: 17347234759768070944, low: 2199678564482154496 },
        Uint128 { high: 10842021724855044340, low: 1374799102801346560 },
        Uint128 { high: 13552527156068805425, low: 1718498878501683200 },
        Uint128 { high: 16940658945086006781, low: 6759809616554491904 },
        Uint128 { high: 10587911840678754238, low: 6530724019560251392 },
        Uint128 { high: 13234889800848442797, low: 17386777061305090048 },
        Uint128 { high: 16543612251060553497, low: 7898413271349198848 },
        Uint128 { high: 10339757656912845935, low: 16465723340661719040 },
        Uint128 { high: 12924697071141057419, low: 15970468157399760896 },
        Uint128 { high: 16155871338926321774, low: 15351399178322313216 },
        Uint128 { high: 10097419586828951109, low: 4982938468024057856 },
        Uint128 { high: 12621774483536188886, low: 10840359103457460224 },
        Uint128 { high: 15777218104420236108, low: 4327076842467049472 },
        Uint128 { high: 9860761315262647567, low: 11927795063396681728 },
        Uint128 { high: 12325951644078309459, low: 10298057810818464256 },
        Uint128 { high: 15407439555097886824, low: 8260886245095692416 },
        Uint128 { high: 9629649721936179265, low: 5163053903184807760 },
        Uint128 { high: 12037062152420224081, low: 11065503397408397604 },
        Uint128 { high: 15046327690525280101, low: 18443565265187884909 },
        Uint128 { high: 9403954806578300063, low: 13833071299956122021 },
        Uint128 { high: 11754943508222875079, low: 12679653106517764622 },
        Uint128 { high: 14693679385278593849, low: 11237880364719817873 },
        Uint128 { high: 18367099231598242312, low: 212292400617608629 },
        Uint128 { high: 11479437019748901445, low: 132682750386005393 },
        Uint128 { high: 14349296274686126806, low: 4777539456409894646 },
        Uint128 { high: 17936620343357658507, low: 15195296357367144115 },
        Uint128 { high: 11210387714598536567, low: 7191217214140771120 },
        Uint128 { high: 14012984643248170709, low: 4377335499248575996 },
        Uint128 { high: 17516230804060213386, low: 10083355392488107899 },
        Uint128 { high: 10947644252537633366, low: 10913783138732455341 },
        Uint128 { high: 13684555315672041708, low: 4418856886560793368 },
        Uint128 { high: 17105694144590052135, low: 5523571108200991710 },
        Uint128 { high: 10691058840368782584, low: 10369760970266701675 },
        Uint128 { high: 13363823550460978230, low: 12962201212833377093 },
        Uint128 { high: 16704779438076222788, low: 6979379479186945559 },
        Uint128 { high: 10440487148797639242, low: 13585484211346616782 },
        Uint128 { high: 13050608935997049053, low: 7758483227328495170 },
        Uint128 { high: 16313261169996311316, low: 14309790052588006866 },
        Uint128 { high: 10195788231247694572, low: 18166990819722280099 },
        Uint128 { high: 12744735289059618216, low: 4261994450943298508 },
        Uint128 { high: 15930919111324522770, low: 5327493063679123135 },
        Uint128 { high: 9956824444577826731, low: 7941369183226839864 },
        Uint128 { high: 12446030555722283414, low: 5315025460606161925 },
        Uint128 { high: 15557538194652854267, low: 15867153862612478215 },
        Uint128 { high: 9723461371658033917, low: 7611128154919104932 },
        Uint128 { high: 12154326714572542396, low: 14125596212076269069 },
        Uint128 { high: 15192908393215677995, low: 17656995265095336337 },
        Uint128 { high: 9495567745759798747, low: 8729779031470891259 },
        Uint128 { high: 11869459682199748434, low: 6300537770911226169 },
        Uint128 { high: 14836824602749685542, low: 17099044250493808519 },
        Uint128 { high: 9273015376718553464, low: 6075216638131242421 },
        Uint128 { high: 11591269220898191830, low: 7594020797664053026 },
        Uint128 { high: 14489086526122739788, low: 269153960225290474 },
        Uint128 { high: 18111358157653424735, low: 336442450281613092 },
        Uint128 { high: 11319598848533390459, low: 7127805559067090039 },
        Uint128 { high: 14149498560666738074, low: 4298070930406474645 },
        Uint128 { high: 17686873200833422592, low: 14595960699862869114 },
        Uint128 { high: 11054295750520889120, low: 9122475437414293196 },
        Uint128 { high: 13817869688151111400, low: 11403094296767866495 },
        Uint128 { high: 17272337110188889250, low: 14253867870959833119 },
        Uint128 { high: 10795210693868055781, low: 13520353437777283603 },
        Uint128 { high: 13494013367335069727, low: 3065383741939440792 },
        Uint128 { high: 16867516709168837158, low: 17666787732706464702 },
        Uint128 { high: 10542197943230523224, low: 6430056314514152535 },
        Uint128 { high: 13177747429038154030, low: 8037570393142690669 },
        Uint128 { high: 16472184286297692538, low: 823590954573587528 },
        Uint128 { high: 10295115178936057836, low: 5126430365035880109 },
        Uint128 { high: 12868893973670072295, low: 6408037956294850136 },
        Uint128 { high: 16086117467087590369, low: 3398361426941174766 },
        Uint128 { high: 10053823416929743980, low: 13653190937906703989 },
        Uint128 { high: 12567279271162179975, low: 17066488672383379986 },
        Uint128 { high: 15709099088952724969, low: 16721424822051837078 },
        Uint128 { high: 9818186930595453106, low: 3533361486141316318 },
        Uint128 { high: 12272733663244316382, low: 13640073894531421206 },
        Uint128 { high: 15340917079055395478, low: 7826720331309500699 },
        Uint128 { high: 9588073174409622174, low: 280014188641050033 },
        Uint128 { high: 11985091468012027717, low: 9573389772656088349 },
        Uint128 { high: 14981364335015034646, low: 16578423234247498340 },
        Uint128 { high: 9363352709384396654, low: 5749828502977298559 },
        Uint128 { high: 11704190886730495817, low: 16410657665576399006 },
        Uint128 { high: 14630238608413119772, low: 6678264026688335046 },
        Uint128 { high: 18287798260516399715, low: 8347830033360418807 },
        Uint128 { high: 11429873912822749822, low: 2911550761636567803 },
        Uint128 { high: 14287342391028437277, low: 12862810488900485561 },
        Uint128 { high: 17859177988785546597, low: 2243455055843443239 },
        Uint128 { high: 11161986242990966623, low: 3708002419115845977 },
        Uint128 { high: 13952482803738708279, low: 23317005467419567 },
        Uint128 { high: 17440603504673385348, low: 13864204312116438171 },
        Uint128 { high: 10900377190420865842, low: 17888499731927549665 },
        Uint128 { high: 13625471488026082303, low: 13137252628054661273 },
        Uint128 { high: 17031839360032602879, low: 11809879766640938687 },
        Uint128 { high: 10644899600020376799, low: 14298703881791668536 },
        Uint128 { high: 13306124500025470999, low: 13261693833812197765 },
        Uint128 { high: 16632655625031838749, low: 11965431273837859302 },
        Uint128 { high: 10395409765644899218, low: 9784237555362356016 },
        Uint128 { high: 12994262207056124023, low: 3006924907348169212 },
        Uint128 { high: 16242827758820155028, low: 17593714189467375227 },
        Uint128 { high: 10151767349262596893, low: 1772699331562333709 },
        Uint128 { high: 12689709186578246116, low: 6827560182880305040 },
        Uint128 { high: 15862136483222807645, low: 8534450228600381300 },
        Uint128 { high: 9913835302014254778, low: 7639874402088932265 },
        Uint128 { high: 12392294127517818473, low: 326470965756389523 },
        Uint128 { high: 15490367659397273091, low: 5019774725622874807 },
        Uint128 { high: 9681479787123295682, low: 831516194300602803 },
        Uint128 { high: 12101849733904119602, low: 10262767279730529311 },
        Uint128 { high: 15127312167380149503, low: 3605087062808385831 },
        Uint128 { high: 9454570104612593439, low: 9170708441896323001 },
        Uint128 { high: 11818212630765741799, low: 6851699533943015847 },
        Uint128 { high: 14772765788457177249, low: 3952938399001381904 },
        Uint128 { high: 9232978617785735780, low: 13999801545444333450 },
        Uint128 { high: 11541223272232169725, low: 17499751931805416813 },
        Uint128 { high: 14426529090290212157, low: 8039631859474607304 },
        Uint128 { high: 18033161362862765196, low: 14661225842770647034 },
        Uint128 { high: 11270725851789228247, low: 18386638188586430204 },
        Uint128 { high: 14088407314736535309, low: 18371611717305649851 },
        Uint128 { high: 17610509143420669137, low: 9129456591349898602 },
        Uint128 { high: 11006568214637918210, low: 17235125415662156386 },
        Uint128 { high: 13758210268297397763, low: 12320534732722919675 },
        Uint128 { high: 17197762835371747204, low: 10788982397476261689 },
        Uint128 { high: 10748601772107342002, low: 15966486035277439364 },
        Uint128 { high: 13435752215134177503, low: 10734735507242023397 },
        Uint128 { high: 16794690268917721879, low: 8806733365625141342 },
        Uint128 { high: 10496681418073576174, low: 12421737381156795195 },
        Uint128 { high: 13120851772591970218, low: 6303799689591218186 },
        Uint128 { high: 16401064715739962772, low: 17103121648843798540 },
        Uint128 { high: 10250665447337476733, low: 1466078993672598280 },
        Uint128 { high: 12813331809171845916, low: 6444284760518135753 },
        Uint128 { high: 16016664761464807395, low: 8055355950647669692 },
        Uint128 { high: 10010415475915504622, low: 2728754459941099605 },
        Uint128 { high: 12513019344894380777, low: 12634315111781150315 },
        Uint128 { high: 15641274181117975972, low: 1957835834444274181 },
        Uint128 { high: 9775796363198734982, low: 10447019433382447171 },
        Uint128 { high: 12219745453998418728, low: 3835402254873283156 },
        Uint128 { high: 15274681817498023410, low: 4794252818591603945 },
        Uint128 { high: 9546676135936264631, low: 7608094030047140370 },
        Uint128 { high: 11933345169920330789, low: 4898431519131537558 },
        Uint128 { high: 14916681462400413486, low: 10734725417341809852 },
        Uint128 { high: 9322925914000258429, low: 2097517367411243254 },
        Uint128 { high: 11653657392500323036, low: 7233582727691441971 },
        Uint128 { high: 14567071740625403795, low: 9041978409614302463 },
        Uint128 { high: 18208839675781754744, low: 6690786993590490175 },
        Uint128 { high: 11380524797363596715, low: 4181741870994056360 },
        Uint128 { high: 14225655996704495894, low: 615491320315182545 },
        Uint128 { high: 17782069995880619867, low: 9992736187248753990 },
        Uint128 { high: 11113793747425387417, low: 3939617107816777292 },
        Uint128 { high: 13892242184281734271, low: 9536207403198359518 },
        Uint128 { high: 17365302730352167839, low: 7308573235570561494 },
        Uint128 { high: 10853314206470104899, low: 11485387299872682790 },
        Uint128 { high: 13566642758087631124, low: 9745048106413465583 },
        Uint128 { high: 16958303447609538905, low: 12181310133016831979 },
        Uint128 { high: 10598939654755961816, low: 695789805494438131 },
        Uint128 { high: 13248674568444952270, low: 869737256868047664 },
        Uint128 { high: 16560843210556190337, low: 10310543607939835387 },
        Uint128 { high: 10350527006597618960, low: 17973304801030866877 },
        Uint128 { high: 12938158758247023701, low: 4019886927579031981 },
        Uint128 { high: 16172698447808779626, low: 9636544677901177880 },
        Uint128 { high: 10107936529880487266, low: 10634526442115624079 },
        Uint128 { high: 12634920662350609083, low: 4069786015789754291 },
        Uint128 { high: 15793650827938261354, low: 475546501309804959 },
        Uint128 { high: 9871031767461413346, low: 4908902581746016004 },
        Uint128 { high: 12338789709326766682, low: 15359500264037295812 },
        Uint128 { high: 15423487136658458353, low: 9976003293191843957 },
        Uint128 { high: 9639679460411536470, low: 17764217104313372234 },
        Uint128 { high: 12049599325514420588, low: 12981899343536939484 },
        Uint128 { high: 15061999156893025735, low: 16227374179421174355 },
        Uint128 { high: 9413749473058141084, low: 17059637889779315828 },
        Uint128 { high: 11767186841322676356, low: 2877803288514593169 },
        Uint128 { high: 14708983551653345445, low: 3597254110643241461 },
        Uint128 { high: 18386229439566681806, low: 9108253656731439730 },
        Uint128 { high: 11491393399729176129, low: 1080972517029761927 },
        Uint128 { high: 14364241749661470161, low: 5962901664714590313 },
        Uint128 { high: 17955302187076837701, low: 12065313099320625795 },
        Uint128 { high: 11222063866923023563, low: 9846663696289085074 },
        Uint128 { high: 14027579833653779454, low: 7696643601933968438 },
        Uint128 { high: 17534474792067224318, low: 397432465562684740 },
        Uint128 { high: 10959046745042015198, low: 14083453346258841675 },
        Uint128 { high: 13698808431302518998, low: 8380944645968776285 },
        Uint128 { high: 17123510539128148748, low: 1252808770606194548 },
        Uint128 { high: 10702194086955092967, low: 10006377518483647401 },
        Uint128 { high: 13377742608693866209, low: 7896285879677171347 },
        Uint128 { high: 16722178260867332761, low: 14482043368023852088 },
        Uint128 { high: 10451361413042082976, low: 2133748077373825699 },
        Uint128 { high: 13064201766302603720, low: 2667185096717282124 },
        Uint128 { high: 16330252207878254650, low: 3333981370896602654 },
        Uint128 { high: 10206407629923909156, low: 6695424375237764563 },
        Uint128 { high: 12758009537404886445, low: 8369280469047205704 },
        Uint128 { high: 15947511921756108056, low: 15073286604736395034 },
        Uint128 { high: 9967194951097567535, low: 9420804127960246896 },
        Uint128 { high: 12458993688871959419, low: 7164319141522920716 },
        Uint128 { high: 15573742111089949274, low: 4343712908476262991 },
        Uint128 { high: 9733588819431218296, low: 7326506586225052274 },
        Uint128 { high: 12166986024289022870, low: 9158133232781315342 },
        Uint128 { high: 15208732530361278588, low: 2224294504121868369 },
        Uint128 { high: 9505457831475799117, low: 10613556101930943539 },
        Uint128 { high: 11881822289344748896, low: 17878631145841067328 },
        Uint128 { high: 14852277861680936121, low: 3901544858591782543 },
        Uint128 { high: 9282673663550585075, low: 13967680582688333850 },
        Uint128 { high: 11603342079438231344, low: 12847914709933029408 },
        Uint128 { high: 14504177599297789180, low: 16059893387416286760 },
        Uint128 { high: 18130221999122236476, low: 1628122660560806834 },
        Uint128 { high: 11331388749451397797, low: 10240948699705280079 },
        Uint128 { high: 14164235936814247246, low: 17412871893058988003 },
        Uint128 { high: 17705294921017809058, low: 12542717829468959196 },
        Uint128 { high: 11065809325636130661, low: 12450884661845487402 },
        Uint128 { high: 13832261657045163327, low: 1728547772024695540 },
        Uint128 { high: 17290327071306454158, low: 15995742770313033137 },
        Uint128 { high: 10806454419566533849, low: 5385653213018257807 },
        Uint128 { high: 13508068024458167311, low: 11343752534700210162 },
        Uint128 { high: 16885085030572709139, low: 9568004649947874798 },
        Uint128 { high: 10553178144107943212, low: 3674159897003727797 },
        Uint128 { high: 13191472680134929015, low: 4592699871254659746 },
        Uint128 { high: 16489340850168661269, low: 1129188820640936779 },
        Uint128 { high: 10305838031355413293, low: 3011586022114279439 },
        Uint128 { high: 12882297539194266616, low: 8376168546070237203 },
        Uint128 { high: 16102871923992833270, low: 10470210682587796503 },
        Uint128 { high: 10064294952495520794, low: 1932195658189984911 },
        Uint128 { high: 12580368690619400992, low: 11638616609592256946 },
        Uint128 { high: 15725460863274251240, low: 14548270761990321183 },
        Uint128 { high: 9828413039546407025, low: 9092669226243950739 },
        Uint128 { high: 12285516299433008781, low: 15977522551232326328 },
        Uint128 { high: 15356895374291260977, low: 6136845133758244198 },
        Uint128 { high: 9598059608932038110, low: 15364743254667372384 },
        Uint128 { high: 11997574511165047638, low: 9982557031479439672 },
        Uint128 { high: 14996968138956309548, low: 3254824252494523782 },
        Uint128 { high: 9373105086847693467, low: 11257637194663853172 },
        Uint128 { high: 11716381358559616834, low: 9460360474902428560 },
        Uint128 { high: 14645476698199521043, low: 2602078556773259892 },
        Uint128 { high: 18306845872749401303, low: 17087656251248738577 },
        Uint128 { high: 11441778670468375814, low: 17597314184671543467 },
        Uint128 { high: 14302223338085469768, low: 12773270693984653526 },
        Uint128 { high: 17877779172606837210, low: 15966588367480816907 },
        Uint128 { high: 11173611982879273256, low: 14590803748102898471 },
        Uint128 { high: 13967014978599091570, low: 18238504685128623089 },
        Uint128 { high: 17458768723248864463, low: 13574758819556003053 },
        Uint128 { high: 10911730452030540289, low: 15401753289863583764 },
        Uint128 { high: 13639663065038175362, low: 5417133557047315993 },
        Uint128 { high: 17049578831297719202, low: 15994788983163920799 },
        Uint128 { high: 10655986769561074501, low: 14608429132904838404 },
        Uint128 { high: 13319983461951343127, low: 4425478360848884292 },
        Uint128 { high: 16649979327439178909, low: 920161932633717461 },
        Uint128 { high: 10406237079649486818, low: 2880944217109767366 },
        Uint128 { high: 13007796349561858522, low: 12824552308241985015 },
        Uint128 { high: 16259745436952323153, low: 6807318348447705460 },
        Uint128 { high: 10162340898095201970, low: 15783789013848285673 },
        Uint128 { high: 12702926122619002463, low: 10506364230455581283 },
        Uint128 { high: 15878657653273753079, low: 8521269269642088700 },
        Uint128 { high: 9924161033296095674, low: 12243322321167387294 },
        Uint128 { high: 12405201291620119593, low: 6080780864604458309 },
        Uint128 { high: 15506501614525149491, low: 12212662099182960790 },
        Uint128 { high: 9691563509078218432, low: 5327070802775656542 },
        Uint128 { high: 12114454386347773040, low: 6658838503469570677 },
        Uint128 { high: 15143067982934716300, low: 8323548129336963346 },
        Uint128 { high: 9464417489334197687, low: 14425589617690377900 },
        Uint128 { high: 11830521861667747109, low: 13420301003685584470 },
        Uint128 { high: 14788152327084683887, low: 2940318199324816876 },
        Uint128 { high: 9242595204427927429, low: 8755227902219092404 },
        Uint128 { high: 11553244005534909286, low: 15555720896201253408 },
        Uint128 { high: 14441555006918636608, low: 10221279083396790952 },
        Uint128 { high: 18051943758648295760, low: 12776598854245988690 },
        Uint128 { high: 11282464849155184850, low: 7985374283903742932 },
        Uint128 { high: 14103081061443981063, low: 758345818024902857 },
        Uint128 { high: 17628851326804976328, low: 14782990327813292283 },
        Uint128 { high: 11018032079253110205, low: 9239368954883307677 },
        Uint128 { high: 13772540099066387756, low: 16160897212031522500 },
        Uint128 { high: 17215675123832984696, low: 1754377441329851509 },
        Uint128 { high: 10759796952395615435, low: 1096485900831157193 },
        Uint128 { high: 13449746190494519293, low: 15205665431321110203 },
        Uint128 { high: 16812182738118149117, low: 5172023733869224042 },
        Uint128 { high: 10507614211323843198, low: 5538357842881958978 },
        Uint128 { high: 13134517764154803997, low: 16146319340457224531 },
        Uint128 { high: 16418147205193504997, low: 6347841120289366951 },
        Uint128 { high: 10261342003245940623, low: 6273243709394548297 },
        Uint128 { high: 12826677504057425779, low: 3229868618315797467 },
        Uint128 { high: 16033346880071782223, low: 17872393828176910546 },
        Uint128 { high: 10020841800044863889, low: 18087775170251650947 },
        Uint128 { high: 12526052250056079862, low: 8774660907532399972 },
        Uint128 { high: 15657565312570099828, low: 1744954097560724157 },
        Uint128 { high: 9785978320356312392, low: 10313968347830228406 },
        Uint128 { high: 12232472900445390490, low: 12892460434787785507 },
        Uint128 { high: 15290591125556738113, low: 6892203506629956076 },
        Uint128 { high: 9556619453472961320, low: 15836842237712192308 },
        Uint128 { high: 11945774316841201651, low: 1349308723430688769 },
        Uint128 { high: 14932217896051502063, low: 15521693959570524673 },
        Uint128 { high: 9332636185032188789, low: 16618587752372659777 },
        Uint128 { high: 11665795231290235987, low: 6938176635183661009 },
        Uint128 { high: 14582244039112794984, low: 4061034775552188357 },
        Uint128 { high: 18227805048890993730, low: 5076293469440235446 },
        Uint128 { high: 11392378155556871081, low: 7784369436827535058 },
        Uint128 { high: 14240472694446088851, low: 14342147814461806726 },
        Uint128 { high: 17800590868057611064, low: 13315998749649870504 },
    ],
});

/// A collection of some common definitions to reduce boilerplate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplication_traits_base {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compute_mul_result {
    pub integer_part: usize,
    pub is_integer: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct compute_mul_parity_result {
    pub parity: bool,
    pub is_integer: bool,
}

impl multiplication_traits_base {
    pub const SIGNIFICAND_BITS: i32 = Ieee754Binary64::SIGNIFICAND_BITS;

    pub const TOTAL_BITS: i32 = Ieee754Binary64::TOTAL_BITS;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct return_sign_t {
    pub _empty: u8,
}

impl return_sign_t {
    #[inline]
    pub unsafe fn handle_sign(s: signed_significand_bits, r: DecimalFpNoIsSigned) -> DecimalFpIsSigned {
        add_sign_to_unsigned_decimal_fp(s.is_negative(), r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct remove_t {
    pub _empty: u8,
}

impl remove_t {
    #[inline(always)]
    pub unsafe fn on_trailing_zeros(mut significand: usize, mut exponent: i32) -> DecimalFpNoIsSigned {
        remove_trailing_zeros_traits::remove_trailing_zeros(&raw mut significand, &raw mut exponent);
        DecimalFpNoIsSigned { significand, exponent }
    }

    #[inline]
    pub unsafe fn no_trailing_zeros(significand: usize, exponent: i32) -> DecimalFpNoIsSigned {
        DecimalFpNoIsSigned { significand, exponent }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct symmetric_boundary {
    pub is_closed: bool,
}

impl symmetric_boundary {
    #[inline]
    pub unsafe fn include_left_endpoint(self) -> bool { self.is_closed }

    #[inline]
    pub unsafe fn include_right_endpoint(self) -> bool { self.is_closed }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct closed {
    pub _empty: u8,
}

impl closed {
    #[inline]
    pub unsafe fn include_left_endpoint() -> bool { true }

    #[inline]
    pub unsafe fn include_right_endpoint() -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct nearest_to_even_t {
    pub _empty: u8,
}

impl nearest_to_even_t {
    #[inline(always)]
    pub unsafe fn delegate(
        p1: signed_significand_bits,
        mut f: to_decimal_dispatcher,
        args: signed_significand_bits,
        args_2: i32,
    ) -> DecimalFpIsSigned {
        to_decimal_dispatcher::call(&raw mut f, Self { _empty: 0 }, args, args_2)
    }

    #[inline]
    pub unsafe fn normal_interval(s: signed_significand_bits) -> symmetric_boundary {
        symmetric_boundary { is_closed: s.has_even_significand_bits() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct to_even_t {
    pub _empty: u8,
}

impl to_even_t {
    #[inline]
    pub unsafe fn prefer_round_down(significand: usize) -> bool { significand % 2 != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct full_t {
    pub _empty: u8,
}

impl full_t {
    #[inline]
    pub unsafe fn get_cache(k: i32) -> Uint128 {
        read_static_data(array::data(CACHE_HOLDER_CACHE.p()).add(k.wrapping_sub(cache_holder::MIN_K) as usize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct remove_trailing_zeros_traits {
    pub _empty: u8,
}

impl remove_trailing_zeros_traits {
    #[inline(always)]
    pub unsafe fn remove_trailing_zeros(significand: *mut usize, exponent: *mut i32) {
        // See https://github.com/jk-jeon/rtz_benchmark.
        // The idea of branchless search below is by reddit users r/pigeon768 and
        // r/TheoreticalDumbass.

        let mut r = rotr((*significand).wrapping_mul(28999941890838049), 8);
        let mut b = r < 184467440738;
        let mut s = b as i32;
        *significand = if b { r } else { *significand };
        r = rotr((*significand).wrapping_mul(182622766329724561), 4);
        b = r < 1844674407370956;
        s = s.wrapping_mul(2).wrapping_add(b as i32);
        *significand = if b { r } else { *significand };
        r = rotr((*significand).wrapping_mul(10330176681277348905), 2);
        b = r < 184467440737095517;
        s = s.wrapping_mul(2).wrapping_add(b as i32);
        *significand = if b { r } else { *significand };
        r = rotr((*significand).wrapping_mul(14757395258967641293), 1);
        b = r < 1844674407370955162;
        s = s.wrapping_mul(2).wrapping_add(b as i32);
        *significand = if b { r } else { *significand };
        *exponent = (*exponent).wrapping_add(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplication_traits {
    pub _empty: u8,
}

impl multiplication_traits {
    #[inline]
    pub unsafe fn compute_mul(u: usize, cache: Uint128) -> compute_mul_result {
        let r = umul192_upper128(u, cache);
        compute_mul_result { integer_part: r.high(), is_integer: r.low() == 0 }
    }

    #[inline]
    pub unsafe fn compute_delta(cache: Uint128, beta: i32) -> usize {
        cache.high().wrapping_shr((multiplication_traits_base::TOTAL_BITS - 1).wrapping_sub(beta) as u32)
    }

    #[inline]
    pub unsafe fn compute_mul_parity(two_f: usize, cache: Uint128, beta: i32) -> compute_mul_parity_result {
        let r = umul192_lower128(two_f, cache);
        compute_mul_parity_result {
            parity: (r.high().wrapping_shr(64i32.wrapping_sub(beta) as u32) & 1) != 0,
            is_integer: ((r.high().wrapping_shl(beta as u32) & 0xffffffffffffffff)
                | r.low().wrapping_shr(64i32.wrapping_sub(beta) as u32))
                == 0,
        }
    }

    #[inline]
    pub unsafe fn compute_left_endpoint_for_shorter_interval_case(cache: Uint128, beta: i32) -> usize {
        cache
            .high()
            .wrapping_sub(cache.high().wrapping_shr((multiplication_traits_base::SIGNIFICAND_BITS + 2) as u32))
            .wrapping_shr(
                (multiplication_traits_base::TOTAL_BITS - multiplication_traits_base::SIGNIFICAND_BITS - 1)
                    .wrapping_sub(beta) as u32,
            )
    }

    #[inline]
    pub unsafe fn compute_right_endpoint_for_shorter_interval_case(cache: Uint128, beta: i32) -> usize {
        cache
            .high()
            .wrapping_add(cache.high().wrapping_shr((multiplication_traits_base::SIGNIFICAND_BITS + 1) as u32))
            .wrapping_shr(
                (multiplication_traits_base::TOTAL_BITS - multiplication_traits_base::SIGNIFICAND_BITS - 1)
                    .wrapping_sub(beta) as u32,
            )
    }

    #[inline]
    pub unsafe fn compute_round_up_for_shorter_interval_case(cache: Uint128, beta: i32) -> usize {
        cache
            .high()
            .wrapping_shr(
                (multiplication_traits_base::TOTAL_BITS - multiplication_traits_base::SIGNIFICAND_BITS - 2)
                    .wrapping_sub(beta) as u32,
            )
            .wrapping_add(1)
            / 2
    }
}

//
// The main algorithm.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl_ {
    pub _empty: u8,
}

impl impl_ {
    pub const CARRIER_BITS: i32 = ieee754_binary_traits::CARRIER_BITS;

    pub const KAPPA: i32 = ((((Self::CARRIER_BITS - Ieee754Binary64::SIGNIFICAND_BITS - 2) as isize
        * floor_log10_pow2_info::MULTIPLY
        - floor_log10_pow2_info::SUBTRACT)
        >> floor_log10_pow2_info::SHIFT)
        - 1) as i32;

    pub const CASE_SHORTER_INTERVAL_LEFT_ENDPOINT_LOWER_THRESHOLD: i32 = 2;

    pub const CASE_SHORTER_INTERVAL_LEFT_ENDPOINT_UPPER_THRESHOLD: i32 = 3;

    pub const CASE_SHORTER_INTERVAL_RIGHT_ENDPOINT_LOWER_THRESHOLD: i32 = 0;

    pub const CASE_SHORTER_INTERVAL_RIGHT_ENDPOINT_UPPER_THRESHOLD: i32 = 3;

    pub const SHORTER_INTERVAL_TIE_LOWER_THRESHOLD: i32 = (-(((Ieee754Binary64::SIGNIFICAND_BITS + 4) as isize
        * floor_log5_pow2_minus_log5_3_info::MULTIPLY
        - floor_log5_pow2_minus_log5_3_info::SUBTRACT)
        >> floor_log5_pow2_minus_log5_3_info::SHIFT) as i32)
        .wrapping_sub(2)
        .wrapping_sub(Ieee754Binary64::SIGNIFICAND_BITS);

    pub const SHORTER_INTERVAL_TIE_UPPER_THRESHOLD: i32 = (-(((Ieee754Binary64::SIGNIFICAND_BITS + 2) as isize
        * floor_log5_pow2_info::MULTIPLY
        - floor_log5_pow2_info::SUBTRACT)
        >> floor_log5_pow2_info::SHIFT) as i32)
        .wrapping_sub(2)
        .wrapping_sub(Ieee754Binary64::SIGNIFICAND_BITS);

    // The main algorithm assumes the input is a normal/subnormal finite number.

    #[inline]
    pub unsafe fn compute_nearest(s: signed_significand_bits, exponent_bits: i32) -> DecimalFpIsSigned {
        let mut two_fc = s.remove_sign_bit_and_shift();
        let mut binary_exponent = exponent_bits;
        // Is the input a normal number?
        // Is the input a subnormal number?
        if binary_exponent != 0 {
            binary_exponent =
                binary_exponent.wrapping_add(Ieee754Binary64::EXPONENT_BIAS - Ieee754Binary64::SIGNIFICAND_BITS);
            // Shorter interval case; proceed like Schubfach.
            // One might think this condition is wrong, since when exponent_bits ==
            // 1 and two_fc == 0, the interval is actually regular. However, it
            // turns out that this seemingly wrong condition is actually fine,
            // because the end result is anyway the same.
            //
            // [binary32]
            // (fc-1/2) * 2^e = 1.175'494'28... * 10^-38
            // (fc-1/4) * 2^e = 1.175'494'31... * 10^-38
            //    fc    * 2^e = 1.175'494'35... * 10^-38
            // (fc+1/2) * 2^e = 1.175'494'42... * 10^-38
            //
            // Hence, shorter_interval_case will return 1.175'494'4 * 10^-38.
            // 1.175'494'3 * 10^-38 is also a correct shortest representation that
            // will be rejected if we assume shorter interval, but 1.175'494'4 *
            // 10^-38 is closer to the true value so it doesn't matter.
            //
            // [binary64]
            // (fc-1/2) * 2^e = 2.225'073'858'507'201'13... * 10^-308
            // (fc-1/4) * 2^e = 2.225'073'858'507'201'25... * 10^-308
            //    fc    * 2^e = 2.225'073'858'507'201'38... * 10^-308
            // (fc+1/2) * 2^e = 2.225'073'858'507'201'63... * 10^-308
            //
            // Hence, shorter_interval_case will return 2.225'073'858'507'201'4 *
            // 10^-308. This is indeed of the shortest length, and it is the unique
            // one closest to the true value among valid representations of the same
            // length.
            // Shorter interval case.
            if two_fc == 0 {
                // Compute k and beta.
                let minus_k = floor_log10_pow2_minus_log10_4_over_3(binary_exponent);
                let beta = binary_exponent.wrapping_add(floor_log2_pow10(minus_k.wrapping_neg()) as i32);
                // Compute xi and zi.
                let cache = full_t::get_cache(minus_k.wrapping_neg());
                let mut xi = multiplication_traits::compute_left_endpoint_for_shorter_interval_case(cache, beta);
                let mut zi = multiplication_traits::compute_right_endpoint_for_shorter_interval_case(cache, beta);
                // If we don't accept the right endpoint and
                // if the right endpoint is an integer, decrease it.
                if !closed::include_right_endpoint()
                    && Self::is_right_endpoint_integer_shorter_interval(binary_exponent)
                {
                    zi = zi.wrapping_sub(1);
                }
                // If we don't accept the left endpoint or
                // if the left endpoint is not an integer, increase it.
                if !closed::include_left_endpoint() || !Self::is_left_endpoint_integer_shorter_interval(binary_exponent)
                {
                    xi = xi.wrapping_add(1);
                }
                // Try bigger divisor.
                // zi is at most floor((f_c + 1/2) * 2^e * 10^k0).
                // Substituting f_c = 2^p and k0 = -floor(log10(3 * 2^(e-2))), we get
                // zi <= floor((2^(p+1) + 1) * 20/3) <= ceil((2^(p+1) + 1)/3) * 20.
                // This computation does not overflow for any of the formats I care about.
                let mut decimal_significand = divide_by_pow10_1(zi);
                // If succeed, remove trailing zeros if necessary and return.
                if decimal_significand.wrapping_mul(10) >= xi {
                    return return_sign_t::handle_sign(
                        s,
                        remove_t::on_trailing_zeros(decimal_significand, minus_k.wrapping_add(1)),
                    );
                }
                // Otherwise, compute the round-up of y.
                decimal_significand = multiplication_traits::compute_round_up_for_shorter_interval_case(cache, beta);
                // When tie occurs, choose one of them according to the rule.
                if to_even_t::prefer_round_down(decimal_significand)
                    && binary_exponent >= Self::SHORTER_INTERVAL_TIE_LOWER_THRESHOLD
                    && binary_exponent <= Self::SHORTER_INTERVAL_TIE_UPPER_THRESHOLD
                {
                    decimal_significand = decimal_significand.wrapping_sub(1);
                } else if decimal_significand < xi {
                    decimal_significand += 1;
                }
                return return_sign_t::handle_sign(s, remove_t::no_trailing_zeros(decimal_significand, minus_k));
            }
            // Normal interval case.
            two_fc |= 1 << (Ieee754Binary64::SIGNIFICAND_BITS + 1);
        } else {
            // Normal interval case.
            binary_exponent = Ieee754Binary64::MIN_EXPONENT - Ieee754Binary64::SIGNIFICAND_BITS;
        }
        //
        // Step 1: Schubfach multiplier calculation.
        //

        let interval_type = nearest_to_even_t::normal_interval(s);
        // Compute k and beta.
        let minus_k = floor_log10_pow2(binary_exponent).wrapping_sub(Self::KAPPA);
        let cache = full_t::get_cache(minus_k.wrapping_neg());
        let beta = binary_exponent.wrapping_add(floor_log2_pow10(minus_k.wrapping_neg()) as i32);
        // Compute zi and deltai.
        // 10^kappa <= deltai < 10^(kappa + 1)
        let deltai = multiplication_traits::compute_delta(cache, beta);
        // For the case of binary32, the result of integer check is not correct for
        // 29711844 * 2^-82
        // = 6.1442653300000000008655037797566933477355632930994033813476... * 10^-18
        // and 29711844 * 2^-81
        // = 1.2288530660000000001731007559513386695471126586198806762695... * 10^-17,
        // and they are the unique counterexamples. However, since 29711844 is even,
        // this does not cause any problem for the endpoints calculations; it can only
        // cause a problem when we need to perform integer check for the center.
        // Fortunately, with these inputs, that branch is never executed, so we are
        // fine.
        let z_result = multiplication_traits::compute_mul((two_fc | 1).wrapping_shl(beta as u32), cache);
        //
        // Step 2: Try larger divisor; remove trailing zeros if necessary.
        //

        let big_divisor: usize = 1000;
        let small_divisor: usize = 100;
        // Using an upper bound on zi, we might be able to optimize the division
        // better than the compiler; we are computing zi / big_divisor here.
        let mut decimal_significand = divide_by_pow10_3(z_result.integer_part);
        let mut r = z_result.integer_part.wrapping_sub(big_divisor.wrapping_mul(decimal_significand));
        'once: {
            if r < deltai {
                // Exclude the right endpoint if necessary.
                if (r | !z_result.is_integer as usize | interval_type.include_right_endpoint() as usize) == 0 {
                    decimal_significand = decimal_significand.wrapping_sub(1);
                    r = big_divisor;
                    break 'once;
                }
            } else if r > deltai {
                break 'once;
            } else {
                // r == deltai; compare fractional parts.
                let x_result = multiplication_traits::compute_mul_parity(two_fc.wrapping_sub(1), cache, beta);
                if !(x_result.parity | (x_result.is_integer & interval_type.include_left_endpoint())) {
                    break 'once;
                }
            }
            // We may need to remove trailing zeros.
            return return_sign_t::handle_sign(
                s,
                remove_t::on_trailing_zeros(decimal_significand, minus_k.wrapping_add(Self::KAPPA).wrapping_add(1)),
            );
        }
        //
        // Step 3: Find the significand with the smaller divisor.
        //

        decimal_significand = decimal_significand.wrapping_mul(10);
        // delta is equal to 10^(kappa + elog10(2) - floor(elog10(2))), so dist cannot
        // be larger than r.
        let mut dist = r.wrapping_sub(deltai / 2).wrapping_add(small_divisor / 2);
        let approx_y_parity = ((dist ^ (small_divisor / 2)) & 1) != 0;
        // Is dist divisible by 10^kappa?
        let divisible_by_small_divisor = check_divisibility_and_divide_by_pow10(&raw mut dist);
        // Add dist / 10^kappa to the significand.
        decimal_significand = decimal_significand.wrapping_add(dist);
        if divisible_by_small_divisor {
            // Check z^(f) >= epsilon^(f).
            // We have either yi == zi - epsiloni or yi == (zi - epsiloni) - 1,
            // where yi == zi - epsiloni if and only if z^(f) >= epsilon^(f).
            // Since there are only 2 possibilities, we only need to care about the
            // parity. Also, zi and r should have the same parity since the divisor
            // is an even number.
            let y_result = multiplication_traits::compute_mul_parity(two_fc, cache, beta);
            if y_result.parity != approx_y_parity {
                decimal_significand = decimal_significand.wrapping_sub(1);
            } else {
                // If z^(f) >= epsilon^(f), we might have a tie
                // when z^(f) == epsilon^(f), or equivalently, when y is an integer.
                // For tie-to-up case, we can just choose the upper one.
                if to_even_t::prefer_round_down(decimal_significand) & y_result.is_integer {
                    decimal_significand = decimal_significand.wrapping_sub(1);
                }
            }
        }
        return_sign_t::handle_sign(
            s,
            remove_t::no_trailing_zeros(decimal_significand, minus_k.wrapping_add(Self::KAPPA)),
        )
    }

    #[inline]
    pub unsafe fn is_right_endpoint_integer_shorter_interval(binary_exponent: i32) -> bool {
        binary_exponent >= Self::CASE_SHORTER_INTERVAL_RIGHT_ENDPOINT_LOWER_THRESHOLD
            && binary_exponent <= Self::CASE_SHORTER_INTERVAL_RIGHT_ENDPOINT_UPPER_THRESHOLD
    }

    #[inline]
    pub unsafe fn is_left_endpoint_integer_shorter_interval(binary_exponent: i32) -> bool {
        binary_exponent >= Self::CASE_SHORTER_INTERVAL_LEFT_ENDPOINT_LOWER_THRESHOLD
            && binary_exponent <= Self::CASE_SHORTER_INTERVAL_LEFT_ENDPOINT_UPPER_THRESHOLD
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct to_decimal_dispatcher {
    pub _empty: u8,
}

impl to_decimal_dispatcher {
    #[inline(always)]
    pub unsafe fn call(
        this: *mut Self,
        p1: nearest_to_even_t,
        s: signed_significand_bits,
        exponent_bits: i32,
    ) -> DecimalFpIsSigned {
        impl_::compute_nearest(s, exponent_bits)
    }
}

//
// The interface function.

#[inline(always)]
pub unsafe fn to_decimal_ex(s: signed_significand_bits, exponent_bits: i32) -> DecimalFpIsSigned {
    // Build policy holder type.
    nearest_to_even_t::delegate(s, to_decimal_dispatcher { _empty: 0 }, s, exponent_bits)
}

#[inline(always)]
pub unsafe fn to_decimal(x: f64) -> DecimalFpIsSigned {
    let br = make_float_bits(x);
    let exponent_bits = br.extract_exponent_bits();
    let s = br.remove_exponent_bits();
    to_decimal_ex(s, exponent_bits)
}
