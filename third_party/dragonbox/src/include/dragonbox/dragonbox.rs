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

use crate::lib::__bit::bit_cast::__Cr_bit_cast_T_34_6f73d;

//
// Utilities for static data.
//

/// Including <array> is an overkill.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct array_uint128_619 {
    pub data_: [uint128; 619],
}

impl array_uint128_619 {
    #[inline]
    pub unsafe fn data(this: *const Self) -> *const uint128 { &raw const (*this).data_ as *const uint128 }
}

/// Platforms may require special instructions for reading static data declared with
/// JKJ_STATIC_DATA_SECTION. Users can specify such instructions by defining the macro
/// JKJ_READ_STATIC_DATA.
#[inline]
pub unsafe fn read_static_data_uint128(ptr: *const uint128) -> uint128 { *ptr }

#[inline]
pub unsafe fn bit_cast_usize_f64(from: *const f64) -> usize { __Cr_bit_cast_T_34_6f73d::<f64, usize>(from) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ieee754_binary64 {
    pub _empty: u8,
}

impl ieee754_binary64 {
    pub const total_bits: i32 = 64;

    pub const significand_bits: i32 = 52;

    pub const exponent_bits: i32 = 11;

    pub const min_exponent: i32 = -1022;

    pub const exponent_bias: i32 = -1023;
}

/// A floating-point format traits class defines ways to interpret a bit pattern of given size as
/// an encoding of floating-point number. This is an implementation of such a traits class,
/// supporting ways to interpret IEEE-754 binary floating-point numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ieee754_binary_traits_ieee754_binary64_usize {
    pub _empty: u8,
}

impl ieee754_binary_traits_ieee754_binary64_usize {
    /// Extract exponent bits from a bit pattern.
    /// The result must be aligned to the LSB so that there is no additional zero paddings
    /// on the right. This function does not do bias adjustment.
    #[inline]
    pub unsafe fn extract_exponent_bits(u: usize) -> i32 {
        u.wrapping_shr(ieee754_binary64::significand_bits as u32) as i32 & ((1 << ieee754_binary64::exponent_bits) - 1)
    }

    /// Remove the exponent bits and extract significand bits together with the sign bit.
    #[inline]
    pub unsafe fn remove_exponent_bits(u: usize) -> usize {
        u & !(((1 << ieee754_binary64::exponent_bits) - 1) << ieee754_binary64::significand_bits)
    }

    /// Shift the obtained signed significand bits to the left by 1 to remove the sign bit.
    #[inline]
    pub unsafe fn remove_sign_bit_and_shift(u: usize) -> usize {
        (u << 1) & ((((1 << (ieee754_binary64::total_bits - 1)) - 1) << 1) | 1)
    }

    #[inline]
    pub unsafe fn is_positive(u: usize) -> bool {
        u < 1 << (ieee754_binary64::significand_bits + ieee754_binary64::exponent_bits)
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
pub struct default_float_bit_carrier_conversion_traits_f64 {
    pub _empty: u8,
}

impl default_float_bit_carrier_conversion_traits_f64 {
    /// Converts the floating-point type into the bit-carrier unsigned integer type.
    #[inline]
    pub unsafe fn float_to_carrier(x: f64) -> usize { bit_cast_usize_f64(&raw const x) }
}

// Convenient wrappers for floating-point traits classes.
// In order to reduce the argument passing overhead, these classes should be as simple as
// possible (e.g., no inheritance, no private non-static data member, etc.; this is an
// unfortunate fact about common ABI convention).

#[repr(C)]
#[derive(Clone, Copy)]
pub struct signed_significand_bits_d87a {
    pub u: usize,
}

impl signed_significand_bits_d87a {
    #[inline]
    pub unsafe fn new(bit_pattern: usize) -> Self { Self { u: bit_pattern } }

    /// Shift the obtained signed significand bits to the left by 1 to remove the sign bit.
    #[inline]
    pub unsafe fn remove_sign_bit_and_shift(self) -> usize {
        ieee754_binary_traits_ieee754_binary64_usize::remove_sign_bit_and_shift(self.u)
    }

    #[inline]
    pub unsafe fn is_negative(self) -> bool { ieee754_binary_traits_ieee754_binary64_usize::is_negative(self.u) }

    #[inline]
    pub unsafe fn has_even_significand_bits(self) -> bool {
        ieee754_binary_traits_ieee754_binary64_usize::has_even_significand_bits(self.u)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct float_bits_48c5 {
    pub u: usize,
}

impl float_bits_48c5 {
    #[inline]
    pub unsafe fn new(bit_pattern: usize) -> Self { Self { u: bit_pattern } }

    /// Extract exponent bits from a bit pattern.
    /// The result must be aligned to the LSB so that there is no additional zero paddings
    /// on the right. This function does not do bias adjustment.
    #[inline]
    pub unsafe fn extract_exponent_bits(self) -> i32 {
        ieee754_binary_traits_ieee754_binary64_usize::extract_exponent_bits(self.u)
    }

    /// Remove the exponent bits and extract significand bits together with the sign bit.
    #[inline]
    pub unsafe fn remove_exponent_bits(self) -> signed_significand_bits_d87a {
        signed_significand_bits_d87a::new(ieee754_binary_traits_ieee754_binary64_usize::remove_exponent_bits(self.u))
    }
}

#[inline]
pub unsafe fn make_float_bits_f64_a4a4(x: f64) -> float_bits_48c5 {
    float_bits_48c5::new(default_float_bit_carrier_conversion_traits_f64::float_to_carrier(x))
}

//
// Bit operation intrinsics.
//

/// Most compilers should be able to optimize this into the ROR instruction.
/// n is assumed to be at most of bit_width bits.
#[inline]
pub unsafe fn rotr_64_usize(n: usize, mut r: u32) -> usize {
    r &= (64usize - 1) as u32;
    n.wrapping_shr(r) | n.wrapping_shl((64usize.wrapping_sub(r as usize) & (64 - 1)) as u32)
}

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct uint128 {
    pub high_: usize,
    pub low_: usize,
}

impl uint128 {
    #[inline]
    pub unsafe fn new(high: usize, low: usize) -> Self { Self { high_: high, low_: low } }

    #[inline]
    pub unsafe fn high(self) -> usize { self.high_ }

    #[inline]
    pub unsafe fn low(self) -> usize { self.low_ }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, n: usize) -> *mut Self {
        // To suppress warning.
        // See https://github.com/fmtlib/fmt/pull/2985.

        let mut carry: usize = 0;
        (*this).low_ = rt::addc((*this).low_, n, 0usize, &raw mut carry);
        (*this).high_ = rt::addc((*this).high_, 0usize, carry, &raw mut carry);
        this
    }
}

#[inline]
pub unsafe fn umul128(x: usize, y: usize) -> uint128 {
    // To silence warning.
    let result = (x as u128).wrapping_mul(y as u128);
    uint128::new((result >> 64) as usize, result as usize)
}

#[inline]
pub unsafe fn umul128_upper64(x: usize, y: usize) -> usize {
    // To silence warning.
    let result = (x as u128).wrapping_mul(y as u128);
    (result >> 64) as usize
}

#[inline]
pub unsafe fn umul192_upper128(x: usize, y: uint128) -> uint128 {
    let mut r = umul128(x, y.high());
    uint128::op_add_assign(&raw mut r, umul128_upper64(x, y.low()));
    r
}

#[inline]
pub unsafe fn umul192_lower128(x: usize, y: uint128) -> uint128 {
    let high = x.wrapping_mul(y.high());
    let high_low = umul128(x, y.low());
    uint128::new(high.wrapping_add(high_low.high()) & 0xffffffffffffffff, high_low.low())
}

/// Specialization for the case when the given tier covers the requested range of input.
/// In this case, do the computation with the given magic numbers.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_compute_impl_ea471<const MIN_EXPONENT: i32, const MAX_EXPONENT: i32> {
    pub _empty: u8,
}

impl log_compute_impl_ea471<{ -1074 }, 971> {
    #[inline]
    pub unsafe fn compute<const N: isize, const M: isize, const K: usize>(e: i32) -> i32 {
        // The sign is irrelevant for the mathematical validity of the formula, but
        // assuming positivity makes the overflow analysis simpler.
        (e as isize).wrapping_mul(N).wrapping_sub(M).wrapping_shr(K as u32) as i32
    }
}

impl log_compute_impl_ea471<{ -292 }, 326> {
    #[inline]
    pub unsafe fn compute_isize_i32(e: i32) -> isize {
        // The sign is irrelevant for the mathematical validity of the formula, but
        // assuming positivity makes the overflow analysis simpler.
        (e as isize)
            .wrapping_mul(floor_log2_pow10_info_2::multiply)
            .wrapping_sub(floor_log2_pow10_info_2::subtract)
            .wrapping_shr(floor_log2_pow10_info_2::shift as u32)
    }
}

/// Specialization for the case when the given tier does not cover the requested range of
/// input. In this case, delegate the computation to the next tier. If the next tier does
/// not exist, then the compilation must fail.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct log_compute_impl_77011<const MIN_EXPONENT: i32, const MAX_EXPONENT: i32, const CURRENT_TIER: usize> {
    pub _empty: u8,
}

pub type compute_impl_1151 = log_compute_impl_77011<{ -1074 }, 971, 0>;

pub type compute_impl_d8f2 = log_compute_impl_77011<{ -1074 }, 971, 1>;

pub type compute_impl_5967 = log_compute_impl_77011<{ -292 }, 326, 0>;

pub type compute_impl_8582 = log_compute_impl_77011<{ -292 }, 326, 1>;

impl compute_impl_1151 {
    #[inline]
    pub unsafe fn log_compute_i32_1145_751dd<const N: isize, const M: isize, const K: usize>(e: i32) -> i32 {
        compute_impl_d8f2::log_compute_i32_1145_1812f::<N, M, K>(e)
    }
}

impl compute_impl_d8f2 {
    #[inline]
    pub unsafe fn log_compute_i32_1145_1812f<const N: isize, const M: isize, const K: usize>(e: i32) -> i32 {
        log_compute_impl_ea471::<{ -1074 }, 971>::compute::<N, M, K>(e)
    }
}

impl compute_impl_5967 {
    #[inline]
    pub unsafe fn log_compute_isize_i32_i32_1145_c19a7(e: i32) -> isize {
        compute_impl_8582::log_compute_isize_i32_i32_1145_c1aa3(e)
    }
}

impl compute_impl_8582 {
    #[inline]
    pub unsafe fn log_compute_isize_i32_i32_1145_c1aa3(e: i32) -> isize {
        log_compute_impl_ea471::<{ -292 }, 326>::compute_isize_i32(e)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log10_pow2_info_2 {
    pub _empty: u8,
}

impl floor_log10_pow2_info_2 {
    pub const multiply: isize = 315653;

    pub const subtract: isize = 0;

    pub const shift: usize = 20;
}

#[inline]
pub unsafe fn floor_log10_pow2_m1074_971_i32_i32(e: i32) -> i32 {
    compute_impl_1151::log_compute_i32_1145_751dd::<
        { floor_log10_pow2_info_2::multiply },
        { floor_log10_pow2_info_2::subtract },
        { floor_log10_pow2_info_2::shift },
    >(e)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log2_pow10_info_2 {
    pub _empty: u8,
}

impl floor_log2_pow10_info_2 {
    pub const multiply: isize = 1741647;

    pub const subtract: isize = 0;

    pub const shift: usize = 19;
}

#[inline]
pub unsafe fn floor_log2_pow10_m292_326_isize_i32(e: i32) -> isize {
    compute_impl_5967::log_compute_isize_i32_i32_1145_c19a7(e)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct floor_log10_pow2_minus_log10_4_over_3_info_2 {
    pub _empty: u8,
}

impl floor_log10_pow2_minus_log10_4_over_3_info_2 {
    pub const multiply: isize = 631305;

    pub const subtract: isize = 261663;

    pub const shift: usize = 21;
}

#[inline]
pub unsafe fn floor_log10_pow2_minus_log10_4_over_3_m1074_971_i32_i32(e: i32) -> i32 {
    compute_impl_1151::log_compute_i32_1145_751dd::<
        { floor_log10_pow2_minus_log10_4_over_3_info_2::multiply },
        { floor_log10_pow2_minus_log10_4_over_3_info_2::subtract },
        { floor_log10_pow2_minus_log10_4_over_3_info_2::shift },
    >(e)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct divide_by_pow10_info_2_usize {
    pub _empty: u8,
}

impl divide_by_pow10_info_2_usize {
    pub const magic_number: usize = 656;

    pub const shift_amount: i32 = 16;
}

#[inline]
pub unsafe fn check_divisibility_and_divide_by_pow10_2_usize(n: *mut usize) -> bool {
    // Make sure the computation for max_n does not overflow.
    let prod = (*n).wrapping_mul(divide_by_pow10_info_2_usize::magic_number);
    let mask: usize = (1 << divide_by_pow10_info_2_usize::shift_amount) - 1;
    let result = (prod & mask) < divide_by_pow10_info_2_usize::magic_number;
    *n = prod.wrapping_shr(divide_by_pow10_info_2_usize::shift_amount as u32);
    result
}

/// Compute floor(n / 10^N) for small N.
/// Precondition: n <= n_max
#[inline]
pub unsafe fn divide_by_pow10_1_usize_60047995031606640(n: usize) -> usize {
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
pub unsafe fn divide_by_pow10_3_usize_9007199254740991999(n: usize) -> usize {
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
pub struct decimal_fp_usize_i32_0_0 {
    pub significand: usize,
    pub exponent: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct decimal_fp_usize_i32_1_0 {
    pub significand: usize,
    pub exponent: i32,
    pub is_negative: bool,
}

#[inline]
pub unsafe fn add_sign_to_unsigned_decimal_fp_usize_i32(
    is_negative: bool,
    r: decimal_fp_usize_i32_0_0,
) -> decimal_fp_usize_i32_1_0 {
    decimal_fp_usize_i32_1_0 { significand: r.significand, exponent: r.exponent, is_negative }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct cache_holder_ieee754_binary64 {
    pub _empty: u8,
}

impl cache_holder_ieee754_binary64 {
    pub const min_k: i32 = -292;
}

pub static cache_holder_ieee754_binary64_cache: rt::Const<array_uint128_619> = rt::Const::new(array_uint128_619 {
    data_: [
        uint128 { high_: 18408377700990114895, low_: 2731688931043774331 },
        uint128 { high_: 11505236063118821809, low_: 8624834609543440813 },
        uint128 { high_: 14381545078898527261, low_: 15392729280356688920 },
        uint128 { high_: 17976931348623159077, low_: 5405853545163697438 },
        uint128 { high_: 11235582092889474423, low_: 5684501474941004851 },
        uint128 { high_: 14044477616111843029, low_: 2493940825248868160 },
        uint128 { high_: 17555597020139803786, low_: 7729112049988473104 },
        uint128 { high_: 10972248137587377366, low_: 9442381049670183594 },
        uint128 { high_: 13715310171984221708, low_: 2579604275232953684 },
        uint128 { high_: 17144137714980277135, low_: 3224505344041192105 },
        uint128 { high_: 10715086071862673209, low_: 8932844867666826922 },
        uint128 { high_: 13393857589828341511, low_: 15777742103010921556 },
        uint128 { high_: 16742321987285426889, low_: 15110491610336264041 },
        uint128 { high_: 10463951242053391806, low_: 2526528228819083170 },
        uint128 { high_: 13079939052566739757, low_: 12381532322878629771 },
        uint128 { high_: 16349923815708424697, low_: 1641857348316123501 },
        uint128 { high_: 10218702384817765435, low_: 12555375888766046948 },
        uint128 { high_: 12773377981022206794, low_: 11082533842530170781 },
        uint128 { high_: 15966722476277758493, low_: 4629795266307937668 },
        uint128 { high_: 9979201547673599058, low_: 5199465050656154995 },
        uint128 { high_: 12474001934591998822, low_: 15722703350174969552 },
        uint128 { high_: 15592502418239998528, low_: 10430007150863936131 },
        uint128 { high_: 9745314011399999080, low_: 6518754469289960082 },
        uint128 { high_: 12181642514249998850, low_: 8148443086612450103 },
        uint128 { high_: 15227053142812498563, low_: 962181821410786820 },
        uint128 { high_: 9516908214257811601, low_: 16742264702877599427 },
        uint128 { high_: 11896135267822264502, low_: 7092772823314835571 },
        uint128 { high_: 14870169084777830627, low_: 18089338065998320272 },
        uint128 { high_: 9293855677986144142, low_: 8999993282035256218 },
        uint128 { high_: 11617319597482680178, low_: 2026619565689294465 },
        uint128 { high_: 14521649496853350222, low_: 11756646493966393889 },
        uint128 { high_: 18152061871066687778, low_: 5472436080603216553 },
        uint128 { high_: 11345038669416679861, low_: 8031958568804398250 },
        uint128 { high_: 14181298336770849826, low_: 14651634229432885716 },
        uint128 { high_: 17726622920963562283, low_: 9091170749936331337 },
        uint128 { high_: 11079139325602226427, low_: 3376138709496513134 },
        uint128 { high_: 13848924157002783033, low_: 18055231442152805129 },
        uint128 { high_: 17311155196253478792, low_: 8733981247408842699 },
        uint128 { high_: 10819471997658424245, low_: 5458738279630526687 },
        uint128 { high_: 13524339997073030306, low_: 11435108867965546263 },
        uint128 { high_: 16905424996341287883, low_: 5070514048102157021 },
        uint128 { high_: 10565890622713304927, low_: 863228270850154186 },
        uint128 { high_: 13207363278391631158, low_: 14914093393844856444 },
        uint128 { high_: 16509204097989538948, low_: 9419244705451294747 },
        uint128 { high_: 10318252561243461842, low_: 15110399977761835025 },
        uint128 { high_: 12897815701554327303, low_: 9664627935347517974 },
        uint128 { high_: 16122269626942909129, low_: 7469098900757009563 },
        uint128 { high_: 10076418516839318205, low_: 16197401859041600737 },
        uint128 { high_: 12595523146049147757, low_: 6411694268519837209 },
        uint128 { high_: 15744403932561434696, low_: 12626303854077184415 },
        uint128 { high_: 9840252457850896685, low_: 7891439908798240260 },
        uint128 { high_: 12300315572313620856, low_: 14475985904425188228 },
        uint128 { high_: 15375394465392026070, low_: 18094982380531485285 },
        uint128 { high_: 9609621540870016294, low_: 6697677969404790400 },
        uint128 { high_: 12012026926087520367, low_: 17595469498610763807 },
        uint128 { high_: 15015033657609400459, low_: 17382650854836066855 },
        uint128 { high_: 9384396036005875287, low_: 8558313775058847833 },
        uint128 { high_: 11730495045007344109, low_: 6086206200396171887 },
        uint128 { high_: 14663118806259180136, low_: 12219443768922602762 },
        uint128 { high_: 18328898507823975170, low_: 15274304711153253453 },
        uint128 { high_: 11455561567389984481, low_: 14158126462898171312 },
        uint128 { high_: 14319451959237480602, low_: 3862600023340550428 },
        uint128 { high_: 17899314949046850752, low_: 14051622066030463843 },
        uint128 { high_: 11187071843154281720, low_: 8782263791269039902 },
        uint128 { high_: 13983839803942852150, low_: 10977829739086299877 },
        uint128 { high_: 17479799754928565188, low_: 4498915137003099038 },
        uint128 { high_: 10924874846830353242, low_: 12035193997481712707 },
        uint128 { high_: 13656093558537941553, low_: 5820620459997365076 },
        uint128 { high_: 17070116948172426941, low_: 11887461593424094249 },
        uint128 { high_: 10668823092607766838, low_: 9735506505103752858 },
        uint128 { high_: 13336028865759708548, low_: 2946011094524915264 },
        uint128 { high_: 16670036082199635685, low_: 3682513868156144080 },
        uint128 { high_: 10418772551374772303, low_: 4607414176811284002 },
        uint128 { high_: 13023465689218465379, low_: 1147581702586717098 },
        uint128 { high_: 16279332111523081723, low_: 15269535183515560085 },
        uint128 { high_: 10174582569701926077, low_: 7237616480483531101 },
        uint128 { high_: 12718228212127407596, low_: 13658706619031801780 },
        uint128 { high_: 15897785265159259495, low_: 17073383273789752225 },
        uint128 { high_: 9936115790724537184, low_: 17588393573759676997 },
        uint128 { high_: 12420144738405671481, low_: 3538747893490044630 },
        uint128 { high_: 15525180923007089351, low_: 9035120885289943692 },
        uint128 { high_: 9703238076879430844, low_: 12564479580947296664 },
        uint128 { high_: 12129047596099288555, low_: 15705599476184120829 },
        uint128 { high_: 15161309495124110694, low_: 15020313326802763132 },
        uint128 { high_: 9475818434452569184, low_: 4776009810824339054 },
        uint128 { high_: 11844773043065711480, low_: 5970012263530423817 },
        uint128 { high_: 14805966303832139350, low_: 7462515329413029772 },
        uint128 { high_: 9253728939895087094, low_: 52386062455755703 },
        uint128 { high_: 11567161174868858867, low_: 9288854614924470437 },
        uint128 { high_: 14458951468586073584, low_: 6999382250228200142 },
        uint128 { high_: 18073689335732591980, low_: 8749227812785250178 },
        uint128 { high_: 11296055834832869987, low_: 14691639419845557169 },
        uint128 { high_: 14120069793541087484, low_: 13752863256379558557 },
        uint128 { high_: 17650087241926359355, low_: 17191079070474448197 },
        uint128 { high_: 11031304526203974597, low_: 8438581409832836171 },
        uint128 { high_: 13789130657754968246, low_: 15159912780718433118 },
        uint128 { high_: 17236413322193710308, low_: 9726518939043265589 },
        uint128 { high_: 10772758326371068942, low_: 15302446373756816801 },
        uint128 { high_: 13465947907963836178, low_: 9904685930341245194 },
        uint128 { high_: 16832434884954795223, low_: 3157485376071780684 },
        uint128 { high_: 10520271803096747014, low_: 8890957387685944784 },
        uint128 { high_: 13150339753870933768, low_: 1890324697752655171 },
        uint128 { high_: 16437924692338667210, low_: 2362905872190818964 },
        uint128 { high_: 10273702932711667006, low_: 6088502188546649757 },
        uint128 { high_: 12842128665889583757, low_: 16833999772538088004 },
        uint128 { high_: 16052660832361979697, low_: 7207441660390446293 },
        uint128 { high_: 10032913020226237310, low_: 16033866083812498693 },
        uint128 { high_: 12541141275282796638, low_: 10818960567910847558 },
        uint128 { high_: 15676426594103495798, low_: 4300328673033783640 },
        uint128 { high_: 9797766621314684873, low_: 16522763475928278487 },
        uint128 { high_: 12247208276643356092, low_: 6818396289628184397 },
        uint128 { high_: 15309010345804195115, low_: 8522995362035230496 },
        uint128 { high_: 9568131466127621947, low_: 3021029092058325108 },
        uint128 { high_: 11960164332659527433, low_: 17611344420355070097 },
        uint128 { high_: 14950205415824409292, low_: 8179122470161673909 },
        uint128 { high_: 9343878384890255807, low_: 14335323580705822001 },
        uint128 { high_: 11679847981112819759, low_: 13307468457454889597 },
        uint128 { high_: 14599809976391024699, low_: 12022649553391224093 },
        uint128 { high_: 18249762470488780874, low_: 10416625923311642212 },
        uint128 { high_: 11406101544055488046, low_: 11122077220497164287 },
        uint128 { high_: 14257626930069360058, low_: 4679224488766679550 },
        uint128 { high_: 17822033662586700072, low_: 15072402647813125245 },
        uint128 { high_: 11138771039116687545, low_: 9420251654883203279 },
        uint128 { high_: 13923463798895859431, low_: 16387000587031392002 },
        uint128 { high_: 17404329748619824289, low_: 15872064715361852098 },
        uint128 { high_: 10877706092887390181, low_: 3002511419460075706 },
        uint128 { high_: 13597132616109237726, low_: 8364825292752482536 },
        uint128 { high_: 16996415770136547158, low_: 1232659579085827362 },
        uint128 { high_: 10622759856335341973, low_: 14605470292210805813 },
        uint128 { high_: 13278449820419177467, low_: 4421779809981343555 },
        uint128 { high_: 16598062275523971834, low_: 915538744049291539 },
        uint128 { high_: 10373788922202482396, low_: 5183897733458195116 },
        uint128 { high_: 12967236152753102995, low_: 6479872166822743895 },
        uint128 { high_: 16209045190941378744, low_: 3488154190101041965 },
        uint128 { high_: 10130653244338361715, low_: 2180096368813151228 },
        uint128 { high_: 12663316555422952143, low_: 16560178516298602747 },
        uint128 { high_: 15829145694278690179, low_: 16088537126945865530 },
        uint128 { high_: 9893216058924181362, low_: 7749492695127472004 },
        uint128 { high_: 12366520073655226703, low_: 463493832054564197 },
        uint128 { high_: 15458150092069033378, low_: 14414425345350368958 },
        uint128 { high_: 9661343807543145861, low_: 13620701859271368503 },
        uint128 { high_: 12076679759428932327, low_: 3190819268807046917 },
        uint128 { high_: 15095849699286165408, low_: 17823582141290972358 },
        uint128 { high_: 9434906062053853380, low_: 11139738838306857724 },
        uint128 { high_: 11793632577567316725, low_: 13924673547883572155 },
        uint128 { high_: 14742040721959145907, low_: 3570783879572301481 },
        uint128 { high_: 18427550902448932383, low_: 18298537904747540563 },
        uint128 { high_: 11517219314030582739, low_: 18354115218108294708 },
        uint128 { high_: 14396524142538228424, low_: 18330958004207980481 },
        uint128 { high_: 17995655178172785531, low_: 4466953431550423985 },
        uint128 { high_: 11247284486357990957, low_: 486002885505321039 },
        uint128 { high_: 14059105607947488696, low_: 5219189625309039203 },
        uint128 { high_: 17573882009934360870, low_: 6523987031636299003 },
        uint128 { high_: 10983676256208975543, low_: 17912549950054850589 },
        uint128 { high_: 13729595320261219429, low_: 17779001419141175332 },
        uint128 { high_: 17161994150326524287, low_: 8388693718644305453 },
        uint128 { high_: 10726246343954077679, low_: 12160462601793772765 },
        uint128 { high_: 13407807929942597099, low_: 10588892233814828052 },
        uint128 { high_: 16759759912428246374, low_: 8624429273841147160 },
        uint128 { high_: 10474849945267653984, low_: 778582277723329071 },
        uint128 { high_: 13093562431584567480, low_: 973227847154161339 },
        uint128 { high_: 16366953039480709350, low_: 1216534808942701674 },
        uint128 { high_: 10229345649675443343, low_: 14595392310871352258 },
        uint128 { high_: 12786682062094304179, low_: 13632554370161802419 },
        uint128 { high_: 15983352577617880224, low_: 12429006944274865119 },
        uint128 { high_: 9989595361011175140, low_: 7768129340171790700 },
        uint128 { high_: 12486994201263968925, low_: 9710161675214738375 },
        uint128 { high_: 15608742751579961156, low_: 16749388112445810872 },
        uint128 { high_: 9755464219737475723, low_: 1244995533423855987 },
        uint128 { high_: 12194330274671844653, low_: 15391302472061983696 },
        uint128 { high_: 15242912843339805817, low_: 5404070034795315908 },
        uint128 { high_: 9526820527087378635, low_: 14906758817815542203 },
        uint128 { high_: 11908525658859223294, low_: 14021762503842039849 },
        uint128 { high_: 14885657073574029118, low_: 8303831092947774003 },
        uint128 { high_: 9303535670983768199, low_: 578208414664970848 },
        uint128 { high_: 11629419588729710248, low_: 14557818573613377272 },
        uint128 { high_: 14536774485912137810, low_: 18197273217016721590 },
        uint128 { high_: 18170968107390172263, low_: 13523219484416126179 },
        uint128 { high_: 11356855067118857664, low_: 15369541205401160718 },
        uint128 { high_: 14196068833898572081, low_: 765182433041899282 },
        uint128 { high_: 17745086042373215101, low_: 5568164059729762006 },
        uint128 { high_: 11090678776483259438, low_: 5785945546544795206 },
        uint128 { high_: 13863348470604074297, low_: 16455803970035769815 },
        uint128 { high_: 17329185588255092872, low_: 6734696907262548557 },
        uint128 { high_: 10830740992659433045, low_: 4209185567039092848 },
        uint128 { high_: 13538426240824291306, low_: 9873167977226253964 },
        uint128 { high_: 16923032801030364133, low_: 3118087934678041647 },
        uint128 { high_: 10576895500643977583, low_: 4254647968387469982 },
        uint128 { high_: 13221119375804971979, low_: 706623942056949573 },
        uint128 { high_: 16526399219756214973, low_: 14718337982853350678 },
        uint128 { high_: 10328999512347634358, low_: 11504804248497038126 },
        uint128 { high_: 12911249390434542948, low_: 5157633273766521850 },
        uint128 { high_: 16139061738043178685, low_: 6447041592208152312 },
        uint128 { high_: 10086913586276986678, low_: 6335244004343789147 },
        uint128 { high_: 12608641982846233347, low_: 17142427042284512242 },
        uint128 { high_: 15760802478557791684, low_: 16816347784428252398 },
        uint128 { high_: 9850501549098619803, low_: 1286845328412881941 },
        uint128 { high_: 12313126936373274753, low_: 15443614715798266138 },
        uint128 { high_: 15391408670466593442, low_: 5469460339465668960 },
        uint128 { high_: 9619630419041620901, low_: 8030098730593431004 },
        uint128 { high_: 12024538023802026126, low_: 14649309431669176659 },
        uint128 { high_: 15030672529752532658, low_: 9088264752731695016 },
        uint128 { high_: 9394170331095332911, low_: 10291851488884697289 },
        uint128 { high_: 11742712913869166139, low_: 8253128342678483707 },
        uint128 { high_: 14678391142336457674, low_: 5704724409920716730 },
        uint128 { high_: 18347988927920572092, low_: 16354277549255671721 },
        uint128 { high_: 11467493079950357558, low_: 998051431430019018 },
        uint128 { high_: 14334366349937946947, low_: 10470936326142299580 },
        uint128 { high_: 17917957937422433684, low_: 8476984389250486571 },
        uint128 { high_: 11198723710889021052, low_: 14521487280136329915 },
        uint128 { high_: 13998404638611276315, low_: 18151859100170412393 },
        uint128 { high_: 17498005798264095394, low_: 18078137856785627588 },
        uint128 { high_: 10936253623915059621, low_: 15910522178918405147 },
        uint128 { high_: 13670317029893824527, low_: 6053094668365842721 },
        uint128 { high_: 17087896287367280659, low_: 2954682317029915497 },
        uint128 { high_: 10679935179604550411, low_: 17987577512639554850 },
        uint128 { high_: 13349918974505688014, low_: 17872785872372055658 },
        uint128 { high_: 16687398718132110018, low_: 13117610303610293765 },
        uint128 { high_: 10429624198832568761, low_: 12810192458183821507 },
        uint128 { high_: 13037030248540710952, low_: 2177682517447613172 },
        uint128 { high_: 16296287810675888690, low_: 2722103146809516465 },
        uint128 { high_: 10185179881672430431, low_: 6313000485183335695 },
        uint128 { high_: 12731474852090538039, low_: 3279564588051781714 },
        uint128 { high_: 15914343565113172548, low_: 17934513790346890854 },
        uint128 { high_: 9946464728195732843, low_: 1985699082112030976 },
        uint128 { high_: 12433080910244666053, low_: 16317181907922202432 },
        uint128 { high_: 15541351137805832567, low_: 6561419329620589328 },
        uint128 { high_: 9713344461128645354, low_: 11018416108653950186 },
        uint128 { high_: 12141680576410806693, low_: 4549648098962661925 },
        uint128 { high_: 15177100720513508366, low_: 10298746142130715310 },
        uint128 { high_: 9485687950320942729, low_: 1825030320404309165 },
        uint128 { high_: 11857109937901178411, low_: 6892973918932774360 },
        uint128 { high_: 14821387422376473014, low_: 4004531380238580046 },
        uint128 { high_: 9263367138985295633, low_: 16337890167931276241 },
        uint128 { high_: 11579208923731619542, low_: 6587304654631931589 },
        uint128 { high_: 14474011154664524427, low_: 17457502855144690294 },
        uint128 { high_: 18092513943330655534, low_: 17210192550503474963 },
        uint128 { high_: 11307821214581659709, low_: 6144684325637283948 },
        uint128 { high_: 14134776518227074636, low_: 12292541425473992839 },
        uint128 { high_: 17668470647783843295, low_: 15365676781842491049 },
        uint128 { high_: 11042794154864902059, low_: 16521077016292638762 },
        uint128 { high_: 13803492693581127574, low_: 16039660251938410548 },
        uint128 { high_: 17254365866976409468, low_: 10826203278068237377 },
        uint128 { high_: 10783978666860255917, low_: 15989749085647424169 },
        uint128 { high_: 13479973333575319897, low_: 6152128301777116499 },
        uint128 { high_: 16849966666969149871, low_: 12301846395648783527 },
        uint128 { high_: 10531229166855718669, low_: 14606183024921571561 },
        uint128 { high_: 13164036458569648337, low_: 4422670725869800739 },
        uint128 { high_: 16455045573212060421, low_: 10140024425764638827 },
        uint128 { high_: 10284403483257537763, low_: 8643358275316593219 },
        uint128 { high_: 12855504354071922204, low_: 6192511825718353620 },
        uint128 { high_: 16069380442589902755, low_: 7740639782147942025 },
        uint128 { high_: 10043362776618689222, low_: 2532056854628769814 },
        uint128 { high_: 12554203470773361527, low_: 12388443105140738075 },
        uint128 { high_: 15692754338466701909, low_: 10873867862998534690 },
        uint128 { high_: 9807971461541688693, low_: 9102010423587778133 },
        uint128 { high_: 12259964326927110866, low_: 15989199047912110570 },
        uint128 { high_: 15324955408658888583, low_: 10763126773035362405 },
        uint128 { high_: 9578097130411805364, low_: 13644483260788183359 },
        uint128 { high_: 11972621413014756705, low_: 17055604075985229199 },
        uint128 { high_: 14965776766268445882, low_: 7484447039699372787 },
        uint128 { high_: 9353610478917778676, low_: 9289465418239495896 },
        uint128 { high_: 11692013098647223345, low_: 11611831772799369870 },
        uint128 { high_: 14615016373309029182, low_: 679731660717048625 },
        uint128 { high_: 18268770466636286477, low_: 10073036612751086589 },
        uint128 { high_: 11417981541647679048, low_: 8601490892183123070 },
        uint128 { high_: 14272476927059598810, low_: 10751863615228903838 },
        uint128 { high_: 17840596158824498513, low_: 4216457482181353989 },
        uint128 { high_: 11150372599265311570, low_: 14164500972431816003 },
        uint128 { high_: 13937965749081639463, low_: 8482254178684994196 },
        uint128 { high_: 17422457186352049329, low_: 5991131704928854841 },
        uint128 { high_: 10889035741470030830, low_: 15273672361649004036 },
        uint128 { high_: 13611294676837538538, low_: 9868718415206479237 },
        uint128 { high_: 17014118346046923173, low_: 3112525982153323238 },
        uint128 { high_: 10633823966279326983, low_: 4251171748059520976 },
        uint128 { high_: 13292279957849158729, low_: 702278666647013315 },
        uint128 { high_: 16615349947311448411, low_: 5489534351736154548 },
        uint128 { high_: 10384593717069655257, low_: 1125115960621402641 },
        uint128 { high_: 12980742146337069071, low_: 6018080969204141205 },
        uint128 { high_: 16225927682921336339, low_: 2910915193077788602 },
        uint128 { high_: 10141204801825835211, low_: 17960223060169475540 },
        uint128 { high_: 12676506002282294014, low_: 17838592806784456521 },
        uint128 { high_: 15845632502852867518, low_: 13074868971625794844 },
        uint128 { high_: 9903520314283042199, low_: 3560107088838733873 },
        uint128 { high_: 12379400392853802748, low_: 18285191916330581054 },
        uint128 { high_: 15474250491067253436, low_: 4409745821703674701 },
        uint128 { high_: 9671406556917033397, low_: 11979463175419572496 },
        uint128 { high_: 12089258196146291747, low_: 1139270913992301908 },
        uint128 { high_: 15111572745182864683, low_: 15259146697772541097 },
        uint128 { high_: 9444732965739290427, low_: 7231123676894144234 },
        uint128 { high_: 11805916207174113034, low_: 4427218577690292388 },
        uint128 { high_: 14757395258967641292, low_: 14757395258967641293 },
        uint128 { high_: 9223372036854775808, low_: 0 },
        uint128 { high_: 11529215046068469760, low_: 0 },
        uint128 { high_: 14411518807585587200, low_: 0 },
        uint128 { high_: 18014398509481984000, low_: 0 },
        uint128 { high_: 11258999068426240000, low_: 0 },
        uint128 { high_: 14073748835532800000, low_: 0 },
        uint128 { high_: 17592186044416000000, low_: 0 },
        uint128 { high_: 10995116277760000000, low_: 0 },
        uint128 { high_: 13743895347200000000, low_: 0 },
        uint128 { high_: 17179869184000000000, low_: 0 },
        uint128 { high_: 10737418240000000000, low_: 0 },
        uint128 { high_: 13421772800000000000, low_: 0 },
        uint128 { high_: 16777216000000000000, low_: 0 },
        uint128 { high_: 10485760000000000000, low_: 0 },
        uint128 { high_: 13107200000000000000, low_: 0 },
        uint128 { high_: 16384000000000000000, low_: 0 },
        uint128 { high_: 10240000000000000000, low_: 0 },
        uint128 { high_: 12800000000000000000, low_: 0 },
        uint128 { high_: 16000000000000000000, low_: 0 },
        uint128 { high_: 10000000000000000000, low_: 0 },
        uint128 { high_: 12500000000000000000, low_: 0 },
        uint128 { high_: 15625000000000000000, low_: 0 },
        uint128 { high_: 9765625000000000000, low_: 0 },
        uint128 { high_: 12207031250000000000, low_: 0 },
        uint128 { high_: 15258789062500000000, low_: 0 },
        uint128 { high_: 9536743164062500000, low_: 0 },
        uint128 { high_: 11920928955078125000, low_: 0 },
        uint128 { high_: 14901161193847656250, low_: 0 },
        uint128 { high_: 9313225746154785156, low_: 4611686018427387904 },
        uint128 { high_: 11641532182693481445, low_: 5764607523034234880 },
        uint128 { high_: 14551915228366851806, low_: 11817445422220181504 },
        uint128 { high_: 18189894035458564758, low_: 5548434740920451072 },
        uint128 { high_: 11368683772161602973, low_: 17302829768357445632 },
        uint128 { high_: 14210854715202003717, low_: 7793479155164643328 },
        uint128 { high_: 17763568394002504646, low_: 14353534962383192064 },
        uint128 { high_: 11102230246251565404, low_: 4359273333062107136 },
        uint128 { high_: 13877787807814456755, low_: 5449091666327633920 },
        uint128 { high_: 17347234759768070944, low_: 2199678564482154496 },
        uint128 { high_: 10842021724855044340, low_: 1374799102801346560 },
        uint128 { high_: 13552527156068805425, low_: 1718498878501683200 },
        uint128 { high_: 16940658945086006781, low_: 6759809616554491904 },
        uint128 { high_: 10587911840678754238, low_: 6530724019560251392 },
        uint128 { high_: 13234889800848442797, low_: 17386777061305090048 },
        uint128 { high_: 16543612251060553497, low_: 7898413271349198848 },
        uint128 { high_: 10339757656912845935, low_: 16465723340661719040 },
        uint128 { high_: 12924697071141057419, low_: 15970468157399760896 },
        uint128 { high_: 16155871338926321774, low_: 15351399178322313216 },
        uint128 { high_: 10097419586828951109, low_: 4982938468024057856 },
        uint128 { high_: 12621774483536188886, low_: 10840359103457460224 },
        uint128 { high_: 15777218104420236108, low_: 4327076842467049472 },
        uint128 { high_: 9860761315262647567, low_: 11927795063396681728 },
        uint128 { high_: 12325951644078309459, low_: 10298057810818464256 },
        uint128 { high_: 15407439555097886824, low_: 8260886245095692416 },
        uint128 { high_: 9629649721936179265, low_: 5163053903184807760 },
        uint128 { high_: 12037062152420224081, low_: 11065503397408397604 },
        uint128 { high_: 15046327690525280101, low_: 18443565265187884909 },
        uint128 { high_: 9403954806578300063, low_: 13833071299956122021 },
        uint128 { high_: 11754943508222875079, low_: 12679653106517764622 },
        uint128 { high_: 14693679385278593849, low_: 11237880364719817873 },
        uint128 { high_: 18367099231598242312, low_: 212292400617608629 },
        uint128 { high_: 11479437019748901445, low_: 132682750386005393 },
        uint128 { high_: 14349296274686126806, low_: 4777539456409894646 },
        uint128 { high_: 17936620343357658507, low_: 15195296357367144115 },
        uint128 { high_: 11210387714598536567, low_: 7191217214140771120 },
        uint128 { high_: 14012984643248170709, low_: 4377335499248575996 },
        uint128 { high_: 17516230804060213386, low_: 10083355392488107899 },
        uint128 { high_: 10947644252537633366, low_: 10913783138732455341 },
        uint128 { high_: 13684555315672041708, low_: 4418856886560793368 },
        uint128 { high_: 17105694144590052135, low_: 5523571108200991710 },
        uint128 { high_: 10691058840368782584, low_: 10369760970266701675 },
        uint128 { high_: 13363823550460978230, low_: 12962201212833377093 },
        uint128 { high_: 16704779438076222788, low_: 6979379479186945559 },
        uint128 { high_: 10440487148797639242, low_: 13585484211346616782 },
        uint128 { high_: 13050608935997049053, low_: 7758483227328495170 },
        uint128 { high_: 16313261169996311316, low_: 14309790052588006866 },
        uint128 { high_: 10195788231247694572, low_: 18166990819722280099 },
        uint128 { high_: 12744735289059618216, low_: 4261994450943298508 },
        uint128 { high_: 15930919111324522770, low_: 5327493063679123135 },
        uint128 { high_: 9956824444577826731, low_: 7941369183226839864 },
        uint128 { high_: 12446030555722283414, low_: 5315025460606161925 },
        uint128 { high_: 15557538194652854267, low_: 15867153862612478215 },
        uint128 { high_: 9723461371658033917, low_: 7611128154919104932 },
        uint128 { high_: 12154326714572542396, low_: 14125596212076269069 },
        uint128 { high_: 15192908393215677995, low_: 17656995265095336337 },
        uint128 { high_: 9495567745759798747, low_: 8729779031470891259 },
        uint128 { high_: 11869459682199748434, low_: 6300537770911226169 },
        uint128 { high_: 14836824602749685542, low_: 17099044250493808519 },
        uint128 { high_: 9273015376718553464, low_: 6075216638131242421 },
        uint128 { high_: 11591269220898191830, low_: 7594020797664053026 },
        uint128 { high_: 14489086526122739788, low_: 269153960225290474 },
        uint128 { high_: 18111358157653424735, low_: 336442450281613092 },
        uint128 { high_: 11319598848533390459, low_: 7127805559067090039 },
        uint128 { high_: 14149498560666738074, low_: 4298070930406474645 },
        uint128 { high_: 17686873200833422592, low_: 14595960699862869114 },
        uint128 { high_: 11054295750520889120, low_: 9122475437414293196 },
        uint128 { high_: 13817869688151111400, low_: 11403094296767866495 },
        uint128 { high_: 17272337110188889250, low_: 14253867870959833119 },
        uint128 { high_: 10795210693868055781, low_: 13520353437777283603 },
        uint128 { high_: 13494013367335069727, low_: 3065383741939440792 },
        uint128 { high_: 16867516709168837158, low_: 17666787732706464702 },
        uint128 { high_: 10542197943230523224, low_: 6430056314514152535 },
        uint128 { high_: 13177747429038154030, low_: 8037570393142690669 },
        uint128 { high_: 16472184286297692538, low_: 823590954573587528 },
        uint128 { high_: 10295115178936057836, low_: 5126430365035880109 },
        uint128 { high_: 12868893973670072295, low_: 6408037956294850136 },
        uint128 { high_: 16086117467087590369, low_: 3398361426941174766 },
        uint128 { high_: 10053823416929743980, low_: 13653190937906703989 },
        uint128 { high_: 12567279271162179975, low_: 17066488672383379986 },
        uint128 { high_: 15709099088952724969, low_: 16721424822051837078 },
        uint128 { high_: 9818186930595453106, low_: 3533361486141316318 },
        uint128 { high_: 12272733663244316382, low_: 13640073894531421206 },
        uint128 { high_: 15340917079055395478, low_: 7826720331309500699 },
        uint128 { high_: 9588073174409622174, low_: 280014188641050033 },
        uint128 { high_: 11985091468012027717, low_: 9573389772656088349 },
        uint128 { high_: 14981364335015034646, low_: 16578423234247498340 },
        uint128 { high_: 9363352709384396654, low_: 5749828502977298559 },
        uint128 { high_: 11704190886730495817, low_: 16410657665576399006 },
        uint128 { high_: 14630238608413119772, low_: 6678264026688335046 },
        uint128 { high_: 18287798260516399715, low_: 8347830033360418807 },
        uint128 { high_: 11429873912822749822, low_: 2911550761636567803 },
        uint128 { high_: 14287342391028437277, low_: 12862810488900485561 },
        uint128 { high_: 17859177988785546597, low_: 2243455055843443239 },
        uint128 { high_: 11161986242990966623, low_: 3708002419115845977 },
        uint128 { high_: 13952482803738708279, low_: 23317005467419567 },
        uint128 { high_: 17440603504673385348, low_: 13864204312116438171 },
        uint128 { high_: 10900377190420865842, low_: 17888499731927549665 },
        uint128 { high_: 13625471488026082303, low_: 13137252628054661273 },
        uint128 { high_: 17031839360032602879, low_: 11809879766640938687 },
        uint128 { high_: 10644899600020376799, low_: 14298703881791668536 },
        uint128 { high_: 13306124500025470999, low_: 13261693833812197765 },
        uint128 { high_: 16632655625031838749, low_: 11965431273837859302 },
        uint128 { high_: 10395409765644899218, low_: 9784237555362356016 },
        uint128 { high_: 12994262207056124023, low_: 3006924907348169212 },
        uint128 { high_: 16242827758820155028, low_: 17593714189467375227 },
        uint128 { high_: 10151767349262596893, low_: 1772699331562333709 },
        uint128 { high_: 12689709186578246116, low_: 6827560182880305040 },
        uint128 { high_: 15862136483222807645, low_: 8534450228600381300 },
        uint128 { high_: 9913835302014254778, low_: 7639874402088932265 },
        uint128 { high_: 12392294127517818473, low_: 326470965756389523 },
        uint128 { high_: 15490367659397273091, low_: 5019774725622874807 },
        uint128 { high_: 9681479787123295682, low_: 831516194300602803 },
        uint128 { high_: 12101849733904119602, low_: 10262767279730529311 },
        uint128 { high_: 15127312167380149503, low_: 3605087062808385831 },
        uint128 { high_: 9454570104612593439, low_: 9170708441896323001 },
        uint128 { high_: 11818212630765741799, low_: 6851699533943015847 },
        uint128 { high_: 14772765788457177249, low_: 3952938399001381904 },
        uint128 { high_: 9232978617785735780, low_: 13999801545444333450 },
        uint128 { high_: 11541223272232169725, low_: 17499751931805416813 },
        uint128 { high_: 14426529090290212157, low_: 8039631859474607304 },
        uint128 { high_: 18033161362862765196, low_: 14661225842770647034 },
        uint128 { high_: 11270725851789228247, low_: 18386638188586430204 },
        uint128 { high_: 14088407314736535309, low_: 18371611717305649851 },
        uint128 { high_: 17610509143420669137, low_: 9129456591349898602 },
        uint128 { high_: 11006568214637918210, low_: 17235125415662156386 },
        uint128 { high_: 13758210268297397763, low_: 12320534732722919675 },
        uint128 { high_: 17197762835371747204, low_: 10788982397476261689 },
        uint128 { high_: 10748601772107342002, low_: 15966486035277439364 },
        uint128 { high_: 13435752215134177503, low_: 10734735507242023397 },
        uint128 { high_: 16794690268917721879, low_: 8806733365625141342 },
        uint128 { high_: 10496681418073576174, low_: 12421737381156795195 },
        uint128 { high_: 13120851772591970218, low_: 6303799689591218186 },
        uint128 { high_: 16401064715739962772, low_: 17103121648843798540 },
        uint128 { high_: 10250665447337476733, low_: 1466078993672598280 },
        uint128 { high_: 12813331809171845916, low_: 6444284760518135753 },
        uint128 { high_: 16016664761464807395, low_: 8055355950647669692 },
        uint128 { high_: 10010415475915504622, low_: 2728754459941099605 },
        uint128 { high_: 12513019344894380777, low_: 12634315111781150315 },
        uint128 { high_: 15641274181117975972, low_: 1957835834444274181 },
        uint128 { high_: 9775796363198734982, low_: 10447019433382447171 },
        uint128 { high_: 12219745453998418728, low_: 3835402254873283156 },
        uint128 { high_: 15274681817498023410, low_: 4794252818591603945 },
        uint128 { high_: 9546676135936264631, low_: 7608094030047140370 },
        uint128 { high_: 11933345169920330789, low_: 4898431519131537558 },
        uint128 { high_: 14916681462400413486, low_: 10734725417341809852 },
        uint128 { high_: 9322925914000258429, low_: 2097517367411243254 },
        uint128 { high_: 11653657392500323036, low_: 7233582727691441971 },
        uint128 { high_: 14567071740625403795, low_: 9041978409614302463 },
        uint128 { high_: 18208839675781754744, low_: 6690786993590490175 },
        uint128 { high_: 11380524797363596715, low_: 4181741870994056360 },
        uint128 { high_: 14225655996704495894, low_: 615491320315182545 },
        uint128 { high_: 17782069995880619867, low_: 9992736187248753990 },
        uint128 { high_: 11113793747425387417, low_: 3939617107816777292 },
        uint128 { high_: 13892242184281734271, low_: 9536207403198359518 },
        uint128 { high_: 17365302730352167839, low_: 7308573235570561494 },
        uint128 { high_: 10853314206470104899, low_: 11485387299872682790 },
        uint128 { high_: 13566642758087631124, low_: 9745048106413465583 },
        uint128 { high_: 16958303447609538905, low_: 12181310133016831979 },
        uint128 { high_: 10598939654755961816, low_: 695789805494438131 },
        uint128 { high_: 13248674568444952270, low_: 869737256868047664 },
        uint128 { high_: 16560843210556190337, low_: 10310543607939835387 },
        uint128 { high_: 10350527006597618960, low_: 17973304801030866877 },
        uint128 { high_: 12938158758247023701, low_: 4019886927579031981 },
        uint128 { high_: 16172698447808779626, low_: 9636544677901177880 },
        uint128 { high_: 10107936529880487266, low_: 10634526442115624079 },
        uint128 { high_: 12634920662350609083, low_: 4069786015789754291 },
        uint128 { high_: 15793650827938261354, low_: 475546501309804959 },
        uint128 { high_: 9871031767461413346, low_: 4908902581746016004 },
        uint128 { high_: 12338789709326766682, low_: 15359500264037295812 },
        uint128 { high_: 15423487136658458353, low_: 9976003293191843957 },
        uint128 { high_: 9639679460411536470, low_: 17764217104313372234 },
        uint128 { high_: 12049599325514420588, low_: 12981899343536939484 },
        uint128 { high_: 15061999156893025735, low_: 16227374179421174355 },
        uint128 { high_: 9413749473058141084, low_: 17059637889779315828 },
        uint128 { high_: 11767186841322676356, low_: 2877803288514593169 },
        uint128 { high_: 14708983551653345445, low_: 3597254110643241461 },
        uint128 { high_: 18386229439566681806, low_: 9108253656731439730 },
        uint128 { high_: 11491393399729176129, low_: 1080972517029761927 },
        uint128 { high_: 14364241749661470161, low_: 5962901664714590313 },
        uint128 { high_: 17955302187076837701, low_: 12065313099320625795 },
        uint128 { high_: 11222063866923023563, low_: 9846663696289085074 },
        uint128 { high_: 14027579833653779454, low_: 7696643601933968438 },
        uint128 { high_: 17534474792067224318, low_: 397432465562684740 },
        uint128 { high_: 10959046745042015198, low_: 14083453346258841675 },
        uint128 { high_: 13698808431302518998, low_: 8380944645968776285 },
        uint128 { high_: 17123510539128148748, low_: 1252808770606194548 },
        uint128 { high_: 10702194086955092967, low_: 10006377518483647401 },
        uint128 { high_: 13377742608693866209, low_: 7896285879677171347 },
        uint128 { high_: 16722178260867332761, low_: 14482043368023852088 },
        uint128 { high_: 10451361413042082976, low_: 2133748077373825699 },
        uint128 { high_: 13064201766302603720, low_: 2667185096717282124 },
        uint128 { high_: 16330252207878254650, low_: 3333981370896602654 },
        uint128 { high_: 10206407629923909156, low_: 6695424375237764563 },
        uint128 { high_: 12758009537404886445, low_: 8369280469047205704 },
        uint128 { high_: 15947511921756108056, low_: 15073286604736395034 },
        uint128 { high_: 9967194951097567535, low_: 9420804127960246896 },
        uint128 { high_: 12458993688871959419, low_: 7164319141522920716 },
        uint128 { high_: 15573742111089949274, low_: 4343712908476262991 },
        uint128 { high_: 9733588819431218296, low_: 7326506586225052274 },
        uint128 { high_: 12166986024289022870, low_: 9158133232781315342 },
        uint128 { high_: 15208732530361278588, low_: 2224294504121868369 },
        uint128 { high_: 9505457831475799117, low_: 10613556101930943539 },
        uint128 { high_: 11881822289344748896, low_: 17878631145841067328 },
        uint128 { high_: 14852277861680936121, low_: 3901544858591782543 },
        uint128 { high_: 9282673663550585075, low_: 13967680582688333850 },
        uint128 { high_: 11603342079438231344, low_: 12847914709933029408 },
        uint128 { high_: 14504177599297789180, low_: 16059893387416286760 },
        uint128 { high_: 18130221999122236476, low_: 1628122660560806834 },
        uint128 { high_: 11331388749451397797, low_: 10240948699705280079 },
        uint128 { high_: 14164235936814247246, low_: 17412871893058988003 },
        uint128 { high_: 17705294921017809058, low_: 12542717829468959196 },
        uint128 { high_: 11065809325636130661, low_: 12450884661845487402 },
        uint128 { high_: 13832261657045163327, low_: 1728547772024695540 },
        uint128 { high_: 17290327071306454158, low_: 15995742770313033137 },
        uint128 { high_: 10806454419566533849, low_: 5385653213018257807 },
        uint128 { high_: 13508068024458167311, low_: 11343752534700210162 },
        uint128 { high_: 16885085030572709139, low_: 9568004649947874798 },
        uint128 { high_: 10553178144107943212, low_: 3674159897003727797 },
        uint128 { high_: 13191472680134929015, low_: 4592699871254659746 },
        uint128 { high_: 16489340850168661269, low_: 1129188820640936779 },
        uint128 { high_: 10305838031355413293, low_: 3011586022114279439 },
        uint128 { high_: 12882297539194266616, low_: 8376168546070237203 },
        uint128 { high_: 16102871923992833270, low_: 10470210682587796503 },
        uint128 { high_: 10064294952495520794, low_: 1932195658189984911 },
        uint128 { high_: 12580368690619400992, low_: 11638616609592256946 },
        uint128 { high_: 15725460863274251240, low_: 14548270761990321183 },
        uint128 { high_: 9828413039546407025, low_: 9092669226243950739 },
        uint128 { high_: 12285516299433008781, low_: 15977522551232326328 },
        uint128 { high_: 15356895374291260977, low_: 6136845133758244198 },
        uint128 { high_: 9598059608932038110, low_: 15364743254667372384 },
        uint128 { high_: 11997574511165047638, low_: 9982557031479439672 },
        uint128 { high_: 14996968138956309548, low_: 3254824252494523782 },
        uint128 { high_: 9373105086847693467, low_: 11257637194663853172 },
        uint128 { high_: 11716381358559616834, low_: 9460360474902428560 },
        uint128 { high_: 14645476698199521043, low_: 2602078556773259892 },
        uint128 { high_: 18306845872749401303, low_: 17087656251248738577 },
        uint128 { high_: 11441778670468375814, low_: 17597314184671543467 },
        uint128 { high_: 14302223338085469768, low_: 12773270693984653526 },
        uint128 { high_: 17877779172606837210, low_: 15966588367480816907 },
        uint128 { high_: 11173611982879273256, low_: 14590803748102898471 },
        uint128 { high_: 13967014978599091570, low_: 18238504685128623089 },
        uint128 { high_: 17458768723248864463, low_: 13574758819556003053 },
        uint128 { high_: 10911730452030540289, low_: 15401753289863583764 },
        uint128 { high_: 13639663065038175362, low_: 5417133557047315993 },
        uint128 { high_: 17049578831297719202, low_: 15994788983163920799 },
        uint128 { high_: 10655986769561074501, low_: 14608429132904838404 },
        uint128 { high_: 13319983461951343127, low_: 4425478360848884292 },
        uint128 { high_: 16649979327439178909, low_: 920161932633717461 },
        uint128 { high_: 10406237079649486818, low_: 2880944217109767366 },
        uint128 { high_: 13007796349561858522, low_: 12824552308241985015 },
        uint128 { high_: 16259745436952323153, low_: 6807318348447705460 },
        uint128 { high_: 10162340898095201970, low_: 15783789013848285673 },
        uint128 { high_: 12702926122619002463, low_: 10506364230455581283 },
        uint128 { high_: 15878657653273753079, low_: 8521269269642088700 },
        uint128 { high_: 9924161033296095674, low_: 12243322321167387294 },
        uint128 { high_: 12405201291620119593, low_: 6080780864604458309 },
        uint128 { high_: 15506501614525149491, low_: 12212662099182960790 },
        uint128 { high_: 9691563509078218432, low_: 5327070802775656542 },
        uint128 { high_: 12114454386347773040, low_: 6658838503469570677 },
        uint128 { high_: 15143067982934716300, low_: 8323548129336963346 },
        uint128 { high_: 9464417489334197687, low_: 14425589617690377900 },
        uint128 { high_: 11830521861667747109, low_: 13420301003685584470 },
        uint128 { high_: 14788152327084683887, low_: 2940318199324816876 },
        uint128 { high_: 9242595204427927429, low_: 8755227902219092404 },
        uint128 { high_: 11553244005534909286, low_: 15555720896201253408 },
        uint128 { high_: 14441555006918636608, low_: 10221279083396790952 },
        uint128 { high_: 18051943758648295760, low_: 12776598854245988690 },
        uint128 { high_: 11282464849155184850, low_: 7985374283903742932 },
        uint128 { high_: 14103081061443981063, low_: 758345818024902857 },
        uint128 { high_: 17628851326804976328, low_: 14782990327813292283 },
        uint128 { high_: 11018032079253110205, low_: 9239368954883307677 },
        uint128 { high_: 13772540099066387756, low_: 16160897212031522500 },
        uint128 { high_: 17215675123832984696, low_: 1754377441329851509 },
        uint128 { high_: 10759796952395615435, low_: 1096485900831157193 },
        uint128 { high_: 13449746190494519293, low_: 15205665431321110203 },
        uint128 { high_: 16812182738118149117, low_: 5172023733869224042 },
        uint128 { high_: 10507614211323843198, low_: 5538357842881958978 },
        uint128 { high_: 13134517764154803997, low_: 16146319340457224531 },
        uint128 { high_: 16418147205193504997, low_: 6347841120289366951 },
        uint128 { high_: 10261342003245940623, low_: 6273243709394548297 },
        uint128 { high_: 12826677504057425779, low_: 3229868618315797467 },
        uint128 { high_: 16033346880071782223, low_: 17872393828176910546 },
        uint128 { high_: 10020841800044863889, low_: 18087775170251650947 },
        uint128 { high_: 12526052250056079862, low_: 8774660907532399972 },
        uint128 { high_: 15657565312570099828, low_: 1744954097560724157 },
        uint128 { high_: 9785978320356312392, low_: 10313968347830228406 },
        uint128 { high_: 12232472900445390490, low_: 12892460434787785507 },
        uint128 { high_: 15290591125556738113, low_: 6892203506629956076 },
        uint128 { high_: 9556619453472961320, low_: 15836842237712192308 },
        uint128 { high_: 11945774316841201651, low_: 1349308723430688769 },
        uint128 { high_: 14932217896051502063, low_: 15521693959570524673 },
        uint128 { high_: 9332636185032188789, low_: 16618587752372659777 },
        uint128 { high_: 11665795231290235987, low_: 6938176635183661009 },
        uint128 { high_: 14582244039112794984, low_: 4061034775552188357 },
        uint128 { high_: 18227805048890993730, low_: 5076293469440235446 },
        uint128 { high_: 11392378155556871081, low_: 7784369436827535058 },
        uint128 { high_: 14240472694446088851, low_: 14342147814461806726 },
        uint128 { high_: 17800590868057611064, low_: 13315998749649870504 },
    ],
});

/// A collection of some common definitions to reduce boilerplate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplication_traits_base_7e8e {
    pub _empty: u8,
}

impl multiplication_traits_base_7e8e {
    pub const significand_bits: i32 = ieee754_binary64::significand_bits;

    pub const total_bits: i32 = ieee754_binary64::total_bits;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplication_traits_base_7e8e_compute_mul_result {
    pub integer_part: usize,
    pub is_integer: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplication_traits_base_7e8e_compute_mul_parity_result {
    pub parity: bool,
    pub is_integer: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct return_sign_t {
    pub _empty: u8,
}

impl return_sign_t {
    #[inline]
    pub unsafe fn handle_sign_79f7(
        s: signed_significand_bits_d87a,
        r: decimal_fp_usize_i32_0_0,
    ) -> decimal_fp_usize_i32_1_0 {
        add_sign_to_unsigned_decimal_fp_usize_i32(s.is_negative(), r)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct remove_t {
    pub _empty: u8,
}

impl remove_t {
    #[inline(always)]
    pub unsafe fn on_trailing_zeros_ieee754_binary64_usize_i32(
        mut significand: usize,
        mut exponent: i32,
    ) -> decimal_fp_usize_i32_0_0 {
        remove_trailing_zeros_traits_remove_t_abf5::remove_trailing_zeros(&raw mut significand, &raw mut exponent);
        decimal_fp_usize_i32_0_0 { significand, exponent }
    }

    #[inline]
    pub unsafe fn no_trailing_zeros_ieee754_binary64_usize_i32(
        significand: usize,
        exponent: i32,
    ) -> decimal_fp_usize_i32_0_0 {
        decimal_fp_usize_i32_0_0 { significand, exponent }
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
    pub unsafe fn delegate_8fdc(
        p1: signed_significand_bits_d87a,
        mut f: to_decimal_dispatcher_868b,
        args: signed_significand_bits_d87a,
        args_4: i32,
    ) -> decimal_fp_usize_i32_1_0 {
        to_decimal_dispatcher_868b::call_nearest_to_even_t(&raw mut f, Self { _empty: 0 }, args, args_4)
    }

    #[inline]
    pub unsafe fn normal_interval_8ac0(s: signed_significand_bits_d87a) -> symmetric_boundary {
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
    pub unsafe fn prefer_round_down_usize(significand: usize) -> bool { significand % 2 != 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct full_t {
    pub _empty: u8,
}

impl full_t {
    #[inline]
    pub unsafe fn get_cache_ieee754_binary64_i32_i32(k: i32) -> uint128 {
        read_static_data_uint128(
            array_uint128_619::data(cache_holder_ieee754_binary64_cache.p())
                .add(k.wrapping_sub(cache_holder_ieee754_binary64::min_k) as usize),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct remove_trailing_zeros_traits_remove_t_abf5 {
    pub _empty: u8,
}

impl remove_trailing_zeros_traits_remove_t_abf5 {
    #[inline(always)]
    pub unsafe fn remove_trailing_zeros(significand: *mut usize, exponent: *mut i32) {
        // See https://github.com/jk-jeon/rtz_benchmark.
        // The idea of branchless search below is by reddit users r/pigeon768 and
        // r/TheoreticalDumbass.

        let mut r = rotr_64_usize((*significand).wrapping_mul(28999941890838049), 8);
        let mut b = r < 184467440738;
        let mut s = b as i32;
        *significand = if b { r } else { *significand };
        r = rotr_64_usize((*significand).wrapping_mul(182622766329724561), 4);
        b = r < 1844674407370956;
        s = s.wrapping_mul(2).wrapping_add(b as i32);
        *significand = if b { r } else { *significand };
        r = rotr_64_usize((*significand).wrapping_mul(10330176681277348905), 2);
        b = r < 184467440737095517;
        s = s.wrapping_mul(2).wrapping_add(b as i32);
        *significand = if b { r } else { *significand };
        r = rotr_64_usize((*significand).wrapping_mul(14757395258967641293), 1);
        b = r < 1844674407370955162;
        s = s.wrapping_mul(2).wrapping_add(b as i32);
        *significand = if b { r } else { *significand };
        *exponent = (*exponent).wrapping_add(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplication_traits_1d93 {
    pub _empty: u8,
}

impl multiplication_traits_1d93 {
    #[inline]
    pub unsafe fn compute_mul(u: usize, cache: uint128) -> multiplication_traits_base_7e8e_compute_mul_result {
        let r = umul192_upper128(u, cache);
        multiplication_traits_base_7e8e_compute_mul_result { integer_part: r.high(), is_integer: r.low() == 0 }
    }

    #[inline]
    pub unsafe fn compute_delta_i32(cache: uint128, beta: i32) -> usize {
        cache.high().wrapping_shr((multiplication_traits_base_7e8e::total_bits - 1).wrapping_sub(beta) as u32)
    }

    #[inline]
    pub unsafe fn compute_mul_parity_i32(
        two_f: usize,
        cache: uint128,
        beta: i32,
    ) -> multiplication_traits_base_7e8e_compute_mul_parity_result {
        let r = umul192_lower128(two_f, cache);
        multiplication_traits_base_7e8e_compute_mul_parity_result {
            parity: (r.high().wrapping_shr(64i32.wrapping_sub(beta) as u32) & 1) != 0,
            is_integer: ((r.high().wrapping_shl(beta as u32) & 0xffffffffffffffff)
                | r.low().wrapping_shr(64i32.wrapping_sub(beta) as u32))
                == 0,
        }
    }

    #[inline]
    pub unsafe fn compute_left_endpoint_for_shorter_interval_case_i32(cache: uint128, beta: i32) -> usize {
        cache
            .high()
            .wrapping_sub(cache.high().wrapping_shr((multiplication_traits_base_7e8e::significand_bits + 2) as u32))
            .wrapping_shr(
                (multiplication_traits_base_7e8e::total_bits - multiplication_traits_base_7e8e::significand_bits - 1)
                    .wrapping_sub(beta) as u32,
            )
    }

    #[inline]
    pub unsafe fn compute_right_endpoint_for_shorter_interval_case_i32(cache: uint128, beta: i32) -> usize {
        cache
            .high()
            .wrapping_add(cache.high().wrapping_shr((multiplication_traits_base_7e8e::significand_bits + 1) as u32))
            .wrapping_shr(
                (multiplication_traits_base_7e8e::total_bits - multiplication_traits_base_7e8e::significand_bits - 1)
                    .wrapping_sub(beta) as u32,
            )
    }

    #[inline]
    pub unsafe fn compute_round_up_for_shorter_interval_case_i32(cache: uint128, beta: i32) -> usize {
        cache
            .high()
            .wrapping_shr(
                (multiplication_traits_base_7e8e::total_bits - multiplication_traits_base_7e8e::significand_bits - 2)
                    .wrapping_sub(beta) as u32,
            )
            .wrapping_add(1)
            / 2
    }
}

//
// The main algorithm.
//

#[repr(C)]
#[derive(Clone, Copy)]
pub struct impl__9210 {
    pub _empty: u8,
}

impl impl__9210 {
    pub const kappa: i32 = 2;

    pub const case_shorter_interval_left_endpoint_lower_threshold: i32 = 2;

    pub const case_shorter_interval_left_endpoint_upper_threshold: i32 = 3;

    pub const case_shorter_interval_right_endpoint_lower_threshold: i32 = 0;

    pub const case_shorter_interval_right_endpoint_upper_threshold: i32 = 3;

    pub const shorter_interval_tie_lower_threshold: i32 = -77;

    pub const shorter_interval_tie_upper_threshold: i32 = -77;

    // The main algorithm assumes the input is a normal/subnormal finite number.

    #[inline]
    pub unsafe fn compute_nearest_return_sign_t_11cb(
        s: signed_significand_bits_d87a,
        exponent_bits: i32,
    ) -> decimal_fp_usize_i32_1_0 {
        let mut two_fc = s.remove_sign_bit_and_shift();
        let mut binary_exponent = exponent_bits;
        // Is the input a normal number?
        // Is the input a subnormal number?
        if binary_exponent != 0 {
            binary_exponent =
                binary_exponent.wrapping_add(ieee754_binary64::exponent_bias - ieee754_binary64::significand_bits);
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
                let minus_k = floor_log10_pow2_minus_log10_4_over_3_m1074_971_i32_i32(binary_exponent);
                let beta =
                    binary_exponent.wrapping_add(floor_log2_pow10_m292_326_isize_i32(minus_k.wrapping_neg()) as i32);
                // Compute xi and zi.
                let cache = full_t::get_cache_ieee754_binary64_i32_i32(minus_k.wrapping_neg());
                let mut xi =
                    multiplication_traits_1d93::compute_left_endpoint_for_shorter_interval_case_i32(cache, beta);
                let mut zi =
                    multiplication_traits_1d93::compute_right_endpoint_for_shorter_interval_case_i32(cache, beta);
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
                let mut decimal_significand = divide_by_pow10_1_usize_60047995031606640(zi);
                // If succeed, remove trailing zeros if necessary and return.
                if decimal_significand.wrapping_mul(10) >= xi {
                    return return_sign_t::handle_sign_79f7(
                        s,
                        remove_t::on_trailing_zeros_ieee754_binary64_usize_i32(
                            decimal_significand,
                            minus_k.wrapping_add(1),
                        ),
                    );
                }
                // Otherwise, compute the round-up of y.
                decimal_significand =
                    multiplication_traits_1d93::compute_round_up_for_shorter_interval_case_i32(cache, beta);
                // When tie occurs, choose one of them according to the rule.
                if to_even_t::prefer_round_down_usize(decimal_significand)
                    && binary_exponent >= Self::shorter_interval_tie_lower_threshold
                    && binary_exponent <= Self::shorter_interval_tie_upper_threshold
                {
                    decimal_significand = decimal_significand.wrapping_sub(1);
                } else if decimal_significand < xi {
                    decimal_significand = decimal_significand.wrapping_add(1);
                }
                return return_sign_t::handle_sign_79f7(
                    s,
                    remove_t::no_trailing_zeros_ieee754_binary64_usize_i32(decimal_significand, minus_k),
                );
            }
            // Normal interval case.
            two_fc |= 1 << (ieee754_binary64::significand_bits + 1);
        } else {
            // Normal interval case.
            binary_exponent = ieee754_binary64::min_exponent - ieee754_binary64::significand_bits;
        }
        //
        // Step 1: Schubfach multiplier calculation.
        //

        let interval_type = nearest_to_even_t::normal_interval_8ac0(s);
        // Compute k and beta.
        let minus_k = floor_log10_pow2_m1074_971_i32_i32(binary_exponent).wrapping_sub(Self::kappa);
        let cache = full_t::get_cache_ieee754_binary64_i32_i32(minus_k.wrapping_neg());
        let beta = binary_exponent.wrapping_add(floor_log2_pow10_m292_326_isize_i32(minus_k.wrapping_neg()) as i32);
        // Compute zi and deltai.
        // 10^kappa <= deltai < 10^(kappa + 1)
        let deltai = multiplication_traits_1d93::compute_delta_i32(cache, beta);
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
        let z_result = multiplication_traits_1d93::compute_mul((two_fc | 1).wrapping_shl(beta as u32), cache);
        //
        // Step 2: Try larger divisor; remove trailing zeros if necessary.
        //

        let big_divisor: usize = 1000;
        let small_divisor: usize = 100;
        // Using an upper bound on zi, we might be able to optimize the division
        // better than the compiler; we are computing zi / big_divisor here.
        let mut decimal_significand = divide_by_pow10_3_usize_9007199254740991999(z_result.integer_part);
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
                let x_result = multiplication_traits_1d93::compute_mul_parity_i32(two_fc.wrapping_sub(1), cache, beta);
                if !(x_result.parity | (x_result.is_integer & interval_type.include_left_endpoint())) {
                    break 'once;
                }
            }
            // We may need to remove trailing zeros.
            return return_sign_t::handle_sign_79f7(
                s,
                remove_t::on_trailing_zeros_ieee754_binary64_usize_i32(
                    decimal_significand,
                    minus_k.wrapping_add(Self::kappa).wrapping_add(1),
                ),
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
        let divisible_by_small_divisor = check_divisibility_and_divide_by_pow10_2_usize(&raw mut dist);
        // Add dist / 10^kappa to the significand.
        decimal_significand = decimal_significand.wrapping_add(dist);
        if divisible_by_small_divisor {
            // Check z^(f) >= epsilon^(f).
            // We have either yi == zi - epsiloni or yi == (zi - epsiloni) - 1,
            // where yi == zi - epsiloni if and only if z^(f) >= epsilon^(f).
            // Since there are only 2 possibilities, we only need to care about the
            // parity. Also, zi and r should have the same parity since the divisor
            // is an even number.
            let y_result = multiplication_traits_1d93::compute_mul_parity_i32(two_fc, cache, beta);
            if y_result.parity != approx_y_parity {
                decimal_significand = decimal_significand.wrapping_sub(1);
            } else {
                // If z^(f) >= epsilon^(f), we might have a tie
                // when z^(f) == epsilon^(f), or equivalently, when y is an integer.
                // For tie-to-up case, we can just choose the upper one.
                if to_even_t::prefer_round_down_usize(decimal_significand) & y_result.is_integer {
                    decimal_significand = decimal_significand.wrapping_sub(1);
                }
            }
        }
        return_sign_t::handle_sign_79f7(
            s,
            remove_t::no_trailing_zeros_ieee754_binary64_usize_i32(
                decimal_significand,
                minus_k.wrapping_add(Self::kappa),
            ),
        )
    }

    #[inline]
    pub unsafe fn is_right_endpoint_integer_shorter_interval(binary_exponent: i32) -> bool {
        binary_exponent >= Self::case_shorter_interval_right_endpoint_lower_threshold
            && binary_exponent <= Self::case_shorter_interval_right_endpoint_upper_threshold
    }

    #[inline]
    pub unsafe fn is_left_endpoint_integer_shorter_interval(binary_exponent: i32) -> bool {
        binary_exponent >= Self::case_shorter_interval_left_endpoint_lower_threshold
            && binary_exponent <= Self::case_shorter_interval_left_endpoint_upper_threshold
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct to_decimal_dispatcher_868b {
    pub _empty: u8,
}

impl to_decimal_dispatcher_868b {
    #[inline(always)]
    pub unsafe fn call_nearest_to_even_t(
        this: *mut Self,
        p1: nearest_to_even_t,
        s: signed_significand_bits_d87a,
        exponent_bits: i32,
    ) -> decimal_fp_usize_i32_1_0 {
        impl__9210::compute_nearest_return_sign_t_11cb(s, exponent_bits)
    }
}

//
// The interface function.
//

#[inline(always)]
pub unsafe fn to_decimal_ex_ea1d(s: signed_significand_bits_d87a, exponent_bits: i32) -> decimal_fp_usize_i32_1_0 {
    // Build policy holder type.
    nearest_to_even_t::delegate_8fdc(s, to_decimal_dispatcher_868b { _empty: 0 }, s, exponent_bits)
}

#[inline(always)]
pub unsafe fn to_decimal_f64_bae6(x: f64) -> decimal_fp_usize_i32_1_0 {
    let br = make_float_bits_f64_a4a4(x);
    let exponent_bits = br.extract_exponent_bits();
    let s = br.remove_exponent_bits();
    to_decimal_ex_ea1d(s, exponent_bits)
}
