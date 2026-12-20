// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/bigint/bigint-shell.cc

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{GetCurrentTimeNanos, __errno_location, cerr, cout, strcmp, strncmp, strtol};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, unique_ptr_i8_array};
use crate::lib::__utility::pair::__Cr_get_T_610_8d36b;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734};
use crate::src::base::logging::V8_Fatal;
use crate::src::bigint::bigint::{
    BitLength, Compare, CountLeadingZeros_usize, DefaultPlatform, Digits, DivideResultLength, FromStringAccumulator,
    ModuloSmall, MultiplyResultLength, MultiplySchoolbook, Platform, Processor, Processor_Destroyer, RWDigits,
    RWDigits_WritableDigitReference, kBarrettThreshold, kBurnikelThreshold, kDigitBits, kFftThreshold,
    kFromStringLargeThreshold, kKaratsubaThreshold, kNewtonInversionThreshold, kToStringFastThreshold, kToomThreshold,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{InvertNewtonScratchSpace, LeftShift};
use crate::src::bigint::tostring::ToStringResultLength;
use crate::test_::common::copies::lib::__math::logarithms::log2_i32_0;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn PrintHelp(argv: *mut *mut i8) -> i32 {
    op_shl_char_traits_i8_i8_ptr(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_char_traits_i8_i8_ptr(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        op_shl_char_traits_i8_i8_ptr(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                cerr.p(),
                                                                c"Usage:\n".as_ptr(),
                                                            ),
                                                            *argv.add(0),
                                                        ),
                                                        c" --help\n".as_ptr(),
                                                    ),
                                                    c"    Print this help and exit.\n".as_ptr(),
                                                ),
                                                *argv.add(0),
                                            ),
                                            c" --list\n".as_ptr(),
                                        ),
                                        c"    List supported tests.\n".as_ptr(),
                                    ),
                                    *argv.add(0),
                                ),
                                c" <testname>\n".as_ptr(),
                            ),
                            c"    Run the specified test (see --list for a list).\n".as_ptr(),
                        ),
                        c"\nOptions when running tests:\n".as_ptr(),
                    ),
                    c"--random-seed R\n".as_ptr(),
                ),
                c"    Initialize the random number generator with this seed.\n".as_ptr(),
            ),
            c"--runs N\n".as_ptr(),
        ),
        c"    Repeat the test N times.\n".as_ptr(),
    );
    1
}

pub type Operation = u32;
pub const kNoOp: Operation = 0;
pub const kList: Operation = 1;
pub const kTest: Operation = 2;
pub const kThresholds: Operation = 3;

pub type Test = u32;
pub const kBarrett: Test = 0;
pub const kBurnikel: Test = 1;
pub const kCachedMod: Test = 2;
pub const kFFT: Test = 3;
pub const kFromString: Test = 4;
pub const kFromStringBase2: Test = 5;
pub const kKaratsuba: Test = 6;
pub const kToom: Test = 7;
pub const kToString: Test = 8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RNG {
    pub state0_: usize,
    pub state1_: usize,
}

impl RNG {
    #[inline]
    pub unsafe fn Initialize(this: *mut Self, seed: isize) {
        (*this).state0_ = Self::MurmurHash3(seed as usize);
        (*this).state1_ = Self::MurmurHash3(!(*this).state0_);
        rt::check!((*this).state0_ != 0 || (*this).state1_ != 0, V8_Fatal, c"state0_ != 0 || state1_ != 0");
    }

    #[inline]
    pub unsafe fn NextUint64(this: *mut Self) -> usize {
        Self::XorShift128(&raw mut (*this).state0_, &raw mut (*this).state1_);
        (*this).state0_.wrapping_add((*this).state1_)
    }

    #[inline]
    pub unsafe fn XorShift128(state0: *mut usize, state1: *mut usize) {
        let mut s1 = *state0;
        let s0 = *state1;
        *state0 = s0;
        s1 ^= s1 << 23;
        s1 ^= s1 >> 17;
        s1 ^= s0;
        s1 ^= s0 >> 26;
        *state1 = s1;
    }

    #[inline]
    pub unsafe fn MurmurHash3(mut h: usize) -> usize {
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51AFD7ED558CCD);
        h ^= h >> 33;
        h = h.wrapping_mul(0xC4CEB9FE1A85EC53);
        h ^= h >> 33;
        h
    }
}

/// Fills {chars} with {char_count} random decimal digits.
pub unsafe fn GenerateRandomDecimalDigits(rng: *mut RNG, chars: *mut i8, char_count: u32) {
    let mut random: usize = 0;
    for i in 0..char_count {
        if random < 10 {
            random = RNG::NextUint64(rng);
        }
        *chars.offset(i as isize) = (b'0' as usize).wrapping_add(random % 10) as i8;
        random = random / 10;
    }
}

/// Fills {Z} with random bits, each bit independent from the others.
/// Useful for benchmarking.
pub unsafe fn GenerateRandomBits(rng: *mut RNG, mut Z: RWDigits) {
    if size_of::<usize>() == 8 {
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut Z.base) {
            let a_1 = RNG::NextUint64(rng);
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), a_1);
            i = i.wrapping_add(1);
        }
    } else {
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut Z.base) {
            let random = RNG::NextUint64(rng);
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), random);
            if i.wrapping_add(1) < Digits::len(&raw mut Z.base) {
                RWDigits_WritableDigitReference::op_assign(
                    &mut RWDigits::op_index(&raw mut Z, i.wrapping_add(1)),
                    random >> 32,
                );
            }
            i = i.wrapping_add(2);
        }
    }
    // Special case: we don't want the MSD to be zero.
    while Digits::msd(&raw mut Z.base) == 0 {
        let a_2 = RNG::NextUint64(rng);
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, Digits::len(&raw mut Z.base).wrapping_sub(1)),
            a_2,
        );
    }
}

/// Fills {Z} with random bits, prioritizing patterns that tend to flush out
/// bugs, i.e. large-ish sequences of all-zero or all-one bits.
pub unsafe fn GenerateRandom(rng: *mut RNG, mut Z: RWDigits) {
    if Digits::len(&raw mut Z.base) == 0 {
        return;
    }
    let mode = (RNG::NextUint64(rng) & 3) as i32;
    if mode == 0 {
        GenerateRandomBits(rng, Z);
        return;
    }
    if mode == 1 {
        // Generate a power of 2, with the lone 1-bit somewhere in the MSD.
        let bit_in_msd = (RNG::NextUint64(rng) % kDigitBits as usize) as i32;
        RWDigits_WritableDigitReference::op_assign(
            &mut RWDigits::op_index(&raw mut Z, Digits::len(&raw mut Z.base).wrapping_sub(1)),
            1usize.wrapping_shl(bit_in_msd as u32),
        );
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut Z.base).wrapping_sub(1) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), 0);
            i = i.wrapping_add(1);
        }
        return;
    }
    // For mode == 2 and mode == 3, generate a random number of 1-bits in the
    // MSD, aligned to the least-significant end.
    let bits_in_msd = (RNG::NextUint64(rng) % kDigitBits as usize) as i32;
    let mut msd: usize = 1usize.wrapping_shl(bits_in_msd as u32).wrapping_sub(1);
    if msd == 0 {
        msd = !0;
    }
    RWDigits_WritableDigitReference::op_assign(
        &mut RWDigits::op_index(&raw mut Z, Digits::len(&raw mut Z.base).wrapping_sub(1)),
        msd,
    );
    if mode == 2 {
        // The non-MSD digits are all 1-bits.
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut Z.base).wrapping_sub(1) {
            RWDigits_WritableDigitReference::op_assign(&mut RWDigits::op_index(&raw mut Z, i), !0);
            i = i.wrapping_add(1);
        }
    } else {
        // mode == 3
        // Each non-MSD digit is either all ones or all zeros.
        let mut random: usize = 0;
        let mut random_bits: i32 = 0;
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut Z.base).wrapping_sub(1) {
            if random_bits == 0 {
                random = RNG::NextUint64(rng);
                random_bits = 64;
            }
            RWDigits_WritableDigitReference::op_assign(
                &mut RWDigits::op_index(&raw mut Z, i),
                if (random & 1) != 0 { !0 } else { 0 },
            );
            random >>= 1;
            random_bits = random_bits.wrapping_sub(1);
            i = i.wrapping_add(1);
        }
    }
}

pub const kCharsPerDigit: i32 = kDigitBits / 4;

pub static kConversionChars: rt::Const<[i8; 37]> = rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

pub unsafe fn FormatHex(ret: *mut basic_string<i8>, mut X: Digits) {
    Digits::Normalize(&raw mut X);
    if Digits::len(&raw mut X) == 0 {
        <basic_string<i8>>::ctor_0(ret, c"0".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut msd = Digits::msd(&raw mut X);
    let msd_leading_zeros = CountLeadingZeros_usize(msd);
    let bit_length =
        Digits::len(&raw mut X).wrapping_mul(kDigitBits as u32).wrapping_sub(msd_leading_zeros as u32) as usize;
    let chars = (bit_length.wrapping_sub(1) / 4).wrapping_add(1);
    if chars > 100000 {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"<BigInt with ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    to_string_usize(t_3.p(), bit_length);
                    t_3.live()
                },
            );
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(ret, t_1.live(), {
                <basic_string<i8>>::ctor_0(t_4.p(), c" bits>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            });
        }
        return;
    }
    let mut result = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(chars, 0)) as *mut i8);
    let _result = rt::guard(&raw mut result);
    for i in 0..chars {
        *result.__Cr_op_index_usize_const_49957(i) = b'?' as i8;
    }
    // Print the number into the string, starting from the last position.
    let mut pos = chars.wrapping_sub(1) as i32;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut X).wrapping_sub(1) {
        let mut d = Digits::op_index(&raw mut X, i);
        for _ in 0..kCharsPerDigit {
            *result.__Cr_op_index_usize_const_49957({
                let v_6 = pos;
                pos = v_6.wrapping_sub(1);
                v_6
            } as usize) = *(kConversionChars.p() as *const i8).add(d & 15);
            d = d >> 4;
        }
        i = i.wrapping_add(1);
    }
    while msd != 0 {
        *result.__Cr_op_index_usize_const_49957({
            let v_7 = pos;
            pos = v_7.wrapping_sub(1);
            v_7
        } as usize) = *(kConversionChars.p() as *const i8).add(msd & 15);
        msd = msd >> 4;
    }
    rt::check!(pos == -1, V8_Fatal, c"pos == -1");
    <basic_string<i8>>::ctor_i8_ptr(ret, result.get(), chars, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThresholdRunner {
    pub line_: basic_string<i8>,
    pub prev_pos_star_: i32,
    pub processor_: *mut ProcessorImpl,
    pub rng_: *mut RNG,
}

impl rt::Destroy for ThresholdRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThresholdRunner) { ThresholdRunner::dtor(this) }
}

impl ThresholdRunner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).line_); }
}

pub type ThresholdRunner_Which = u32;
impl ThresholdRunner {
    pub const kKaratsuba: ThresholdRunner_Which = 0;
    pub const kBurnikel: ThresholdRunner_Which = 1;
    pub const kToString: ThresholdRunner_Which = 2;
    pub const kFromString: ThresholdRunner_Which = 3;
    pub const kToom: ThresholdRunner_Which = 4;
    pub const kFFT: ThresholdRunner_Which = 5;
    pub const kBarrett: ThresholdRunner_Which = 6;
    pub const kNewton: ThresholdRunner_Which = 7;

    #[inline]
    pub unsafe fn ctor(this: *mut Self, processor: *mut ProcessorImpl, rng: *mut RNG) {
        <basic_string<i8>>::ctor_0_usize_i8_allocator_i8_ref_1051(
            &raw mut (*this).line_,
            101,
            b' ' as i8,
            rt::zeroed!(allocator<i8>),
        );
        (*this).prev_pos_star_ = 0;
        (*this).processor_ = processor;
        (*this).rng_ = rng;
    }

    #[inline]
    pub unsafe fn Measure(this: *mut Self, which: ThresholdRunner_Which) {
        let mut estimate: u32 = 0;
        rt::local!(base_name, basic_string<i8>);
        <basic_string<i8>>::ctor(base_name);
        let _base_name = rt::guard(base_name);
        rt::local!(other_name, basic_string<i8>);
        <basic_string<i8>>::ctor(other_name);
        let _other_name = rt::guard(other_name);
        let mut base: Option<unsafe fn(*mut ProcessorImpl, RWDigits, Digits, Digits)> = None;
        let mut other: Option<unsafe fn(*mut ProcessorImpl, RWDigits, Digits, Digits)> = None;
        let mut a_len_factor: u32 = 1; // 2 for divisions.
        match which {
            Self::kKaratsuba => {
                estimate = kKaratsubaThreshold;
                base = Some(Self::Schoolbook);
                other = Some(Self::Karatsuba);
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Schoolbook".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Karatsuba".as_ptr());
            }
            Self::kBurnikel => {
                a_len_factor = 2;
                estimate = kBurnikelThreshold;
                base = Some(Self::DivideSchoolbook);
                other = Some(Self::Burnikel);
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Schoolbook".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Burnikel-Ziegler".as_ptr());
            }
            Self::kToString => {
                estimate = kToStringFastThreshold;
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Classic".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Fast ToString".as_ptr());
            }
            Self::kFromString => {
                estimate = kFromStringLargeThreshold;
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Classic".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Large FromString".as_ptr());
            }
            Self::kToom => {
                estimate = kToomThreshold;
                base = Some(Self::Karatsuba);
                other = Some(Self::Toom);
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Karatsuba".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Toom-Cook".as_ptr());
            }
            Self::kFFT => {
                estimate = kFftThreshold;
                base = Some(Self::Toom);
                other = Some(Self::FFT);
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Toom-Cook".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"FFT".as_ptr());
            }
            Self::kBarrett => {
                a_len_factor = 2;
                estimate = kBarrettThreshold;
                base = Some(Self::Burnikel);
                other = Some(Self::Barrett);
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Burnikel-Ziegler".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Barrett".as_ptr());
            }
            Self::kNewton => {
                estimate = kNewtonInversionThreshold;
                base = Some(Self::Invert);
                other = Some(Self::Newton);
                <basic_string<i8>>::op_assign_i8_ptr(base_name, c"Invert".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(other_name, c"Newton".as_ptr());
            }
            _ => {}
        }
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"#########################################################\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(
            op_shl_i8_char_traits_i8_allocator_i8(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_i8_char_traits_i8_allocator_i8(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"##  ".as_ptr()),
                        base_name,
                    ),
                    c" vs. ".as_ptr(),
                ),
                other_name,
            ),
            c"\n".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"#########################################################\n".as_ptr());
        let min: u32 = rt::f64_to_u32(estimate as f64 * 0.5);
        let mut max = estimate.wrapping_mul(2);
        let mut delta = max.wrapping_sub(min) / 100;
        if delta == 0 {
            delta = 1;
        }
        let mut finding_lower = true;
        let mut finding_upper = true;
        let mut lower: u32 = 0;
        let mut upper: u32 = 0;
        // Over-allocate all storage to support bumping {max} by up to 2x if
        // needed.
        let mut a_mem = Storage::new(
            2u32.wrapping_mul(max).wrapping_mul(a_len_factor),
            Processor::platform((*this).processor_ as *mut Processor),
        );
        let _a_mem = rt::guard(&raw mut a_mem);
        // V8_ADVANCED_BIGINT_ALGORITHMS
        let b_mem_size: u32 = if which == Self::kNewton {
            InvertNewtonScratchSpace(2u32.wrapping_mul(max))
        } else {
            2u32.wrapping_mul(max)
        };
        let mut b_mem = Storage::new(b_mem_size, Processor::platform((*this).processor_ as *mut Processor));
        let _b_mem = rt::guard(&raw mut b_mem);
        // Multiplication needs 2 * size (where size <= 2 * max).
        // Division needs size + 1 for the quotient plus size for the remainder.
        let mut z_mem = Storage::new(
            4u32.wrapping_mul(max).wrapping_add(1),
            Processor::platform((*this).processor_ as *mut Processor),
        );
        let _z_mem = rt::guard(&raw mut z_mem);
        // We can't simply use {ToStringResultLength} because that wants to look
        // at specific Digits, whereas we preallocate for a maximum size. The
        // production code approximates lengths, so we add some slack.
        // {log2} will be constexpr in C++26.
        if ThresholdRunner_Measure_kBitsPerDecimalDigit_guard.begin() {
            *ThresholdRunner_Measure_kBitsPerDecimalDigit.start() = log2_i32_0(10);
            ThresholdRunner_Measure_kBitsPerDecimalDigit_guard.end();
        }
        let mut string_len: u32 = rt::f64_to_u32(
            rt::math::ceil(
                2u32.wrapping_mul(max).wrapping_mul(kDigitBits as u32) as f64
                    / *ThresholdRunner_Measure_kBitsPerDecimalDigit.p(),
            ) + ThresholdRunner_Measure_kSlack as f64,
        );
        let original_string_len = string_len;
        let string = rt::operator_new(rt::array_size::<i8>(string_len as usize, 0)) as *mut i8;
        let mut size = min;
        while size <= max {
            let mut A = RWDigits::new(Storage::get(&raw mut a_mem), size.wrapping_mul(a_len_factor));
            // V8_ADVANCED_BIGINT_ALGORITHMS
            let b_len: u32 = if which == Self::kNewton { InvertNewtonScratchSpace(size) } else { size };
            let B = RWDigits::new(Storage::get(&raw mut b_mem), b_len);
            let Z = RWDigits::new(Storage::get(&raw mut z_mem), size.wrapping_mul(2).wrapping_add(1));
            let mut base_total: isize = 0;
            let mut other_total: isize = 0;
            let mut count: i32 = 0;
            while base_total < ThresholdRunner_Measure_kMinNs
                && other_total < ThresholdRunner_Measure_kMinNs
                && count < 1000
            {
                if which == Self::kFromString {
                    let char_count: u32 = rt::f64_to_u32(rt::math::floor(
                        size.wrapping_mul(kDigitBits as u32) as f64 / *ThresholdRunner_Measure_kBitsPerDecimalDigit.p(),
                    ));
                    GenerateRandomDecimalDigits((*this).rng_, string, char_count);
                    {
                        let mut start = GetCurrentTimeNanos();
                        let mut acc = FromStringAccumulator::new(
                            2u32.wrapping_mul(max),
                            Processor::platform((*this).processor_ as *mut Processor),
                        );
                        let _acc = rt::guard(&raw mut acc);
                        FromStringAccumulator::Parse_i8_ptr(
                            &raw mut acc,
                            string,
                            string.offset(char_count as isize),
                            10,
                        );
                        ProcessorImpl::FromStringClassic((*this).processor_, Z, &raw mut acc);
                        base_total = base_total.wrapping_add(GetCurrentTimeNanos().wrapping_sub(start));
                    }
                    {
                        let mut start = GetCurrentTimeNanos();
                        let mut acc = FromStringAccumulator::new(
                            2u32.wrapping_mul(max),
                            Processor::platform((*this).processor_ as *mut Processor),
                        );
                        let _acc_2 = rt::guard(&raw mut acc);
                        FromStringAccumulator::Parse_i8_ptr(
                            &raw mut acc,
                            string,
                            string.offset(char_count as isize),
                            10,
                        );
                        ProcessorImpl::FromStringLarge((*this).processor_, Z, &raw mut acc);
                        other_total = other_total.wrapping_add(GetCurrentTimeNanos().wrapping_sub(start));
                    }
                    count = count.wrapping_add(1);
                    continue;
                }
                GenerateRandomBits((*this).rng_, A);
                if which == Self::kToString {
                    string_len = original_string_len;
                    let mut start = GetCurrentTimeNanos();
                    ProcessorImpl::ToStringImpl(
                        (*this).processor_,
                        string,
                        &raw mut string_len,
                        &raw mut A.base,
                        10,
                        false,
                        false,
                    );
                    base_total = base_total.wrapping_add(GetCurrentTimeNanos().wrapping_sub(start));
                    string_len = original_string_len;
                    start = GetCurrentTimeNanos();
                    ProcessorImpl::ToStringImpl(
                        (*this).processor_,
                        string,
                        &raw mut string_len,
                        &raw mut A.base,
                        10,
                        false,
                        true,
                    );
                    other_total = other_total.wrapping_add(GetCurrentTimeNanos().wrapping_sub(start));
                    count = count.wrapping_add(1);
                    continue;
                }
                if which == Self::kNewton {
                    let shift = CountLeadingZeros_usize(Digits::msd(&raw mut A.base));
                    if shift != 0 {
                        LeftShift(A, A.base, shift);
                    }
                } else {
                    GenerateRandomBits((*this).rng_, B);
                }
                let mut start = GetCurrentTimeNanos();
                rt::known(base)((*this).processor_, Z, A.base, B.base);
                base_total = base_total.wrapping_add(GetCurrentTimeNanos().wrapping_sub(start));
                start = GetCurrentTimeNanos();
                rt::known(other)((*this).processor_, Z, A.base, B.base);
                other_total = other_total.wrapping_add(GetCurrentTimeNanos().wrapping_sub(start));
                count = count.wrapping_add(1);
            }
            if base_total < other_total {
                if finding_lower {
                    lower = size.wrapping_add(1);
                }
                finding_upper = true;
                // Make sure we keep trying until we have an upper bound.
                max = max.max(size.wrapping_mul(11) / 10);
                // But not beyond what we have allocated memory for.
                max = estimate.wrapping_mul(4).min(max);
            } else {
                finding_lower = false;
                if finding_upper {
                    upper = size;
                    finding_upper = false;
                    // Make sure we get enough data points above the first success case.
                    max = max.max(size.wrapping_mul(11) / 10);
                    // But not beyond what we have allocated memory for.
                    max = estimate.wrapping_mul(4).min(max);
                }
            }
            Self::Plot(this, base_total, other_total);
            let base_time: isize = rt::div(base_total, count as isize) / 1000;
            let other_time: isize = rt::div(other_total, count as isize) / 1000;
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_isize(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_i8_char_traits_i8_allocator_i8(
                                    op_shl_char_traits_i8_i8_ptr(
                                        ostream::op_shl_isize(
                                            op_shl_char_traits_i8_i8_ptr(
                                                op_shl_i8_char_traits_i8_allocator_i8(
                                                    op_shl_char_traits_i8_i8_ptr(
                                                        ostream::op_shl_u32(
                                                            op_shl_char_traits_i8_i8_ptr(
                                                                op_shl_i8_char_traits_i8_allocator_i8(
                                                                    cout.p(),
                                                                    &raw const (*this).line_,
                                                                ),
                                                                c" size: ".as_ptr(),
                                                            ),
                                                            size,
                                                        ),
                                                        c" ".as_ptr(),
                                                    ),
                                                    base_name,
                                                ),
                                                c": ".as_ptr(),
                                            ),
                                            base_time,
                                        ),
                                        c" μs, ".as_ptr(),
                                    ),
                                    other_name,
                                ),
                                c": ".as_ptr(),
                            ),
                            other_time,
                        ),
                        c" μs (".as_ptr(),
                    ),
                    count,
                ),
                c" data points)\n".as_ptr(),
            );
            size = size.wrapping_add(delta);
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(cout.p(), c"A good threshold would be between ".as_ptr()),
                        lower,
                    ),
                    c" and ".as_ptr(),
                ),
                upper,
            ),
            c".\n\n".as_ptr(),
        );
    }
}

/// We can't simply use {ToStringResultLength} because that wants to look
/// at specific Digits, whereas we preallocate for a maximum size. The
/// production code approximates lengths, so we add some slack.
/// {log2} will be constexpr in C++26.
pub static ThresholdRunner_Measure_kBitsPerDecimalDigit: rt::Late<f64> = rt::Late::zeroed();

pub static ThresholdRunner_Measure_kBitsPerDecimalDigit_guard: rt::StaticGuard = rt::StaticGuard::new();

pub const ThresholdRunner_Measure_kSlack: u32 = 20;

pub const ThresholdRunner_Measure_kMinNs: isize = 100_000_000;

impl ThresholdRunner {
    #[inline]
    pub unsafe fn Schoolbook(p1: *mut ProcessorImpl, Z: RWDigits, A: Digits, B: Digits) { MultiplySchoolbook(Z, A, B); }

    #[inline]
    pub unsafe fn Karatsuba(processor: *mut ProcessorImpl, Z: RWDigits, A: Digits, B: Digits) {
        ProcessorImpl::MultiplyKaratsuba(processor, Z, A, B);
    }

    #[inline]
    pub unsafe fn DivideSchoolbook(processor: *mut ProcessorImpl, mut Z: RWDigits, mut A: Digits, mut B: Digits) {
        let mut ignored_remainder = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        ProcessorImpl::DivideSchoolbook(processor, &raw mut Z, &raw mut ignored_remainder, &raw mut A, &raw mut B);
    }

    #[inline]
    pub unsafe fn Burnikel(processor: *mut ProcessorImpl, Z: RWDigits, A: Digits, B: Digits) {
        let ignored_remainder = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        ProcessorImpl::DivideBurnikelZiegler(processor, Z, ignored_remainder, A, B);
    }

    #[inline]
    pub unsafe fn Toom(processor: *mut ProcessorImpl, Z: RWDigits, A: Digits, B: Digits) {
        ProcessorImpl::MultiplyToomCook(processor, Z, A, B);
    }

    #[inline]
    pub unsafe fn FFT(processor: *mut ProcessorImpl, Z: RWDigits, A: Digits, B: Digits) {
        ProcessorImpl::MultiplyFFT(processor, Z, A, B);
    }

    #[inline]
    pub unsafe fn Barrett(processor: *mut ProcessorImpl, mut Z: RWDigits, A: Digits, mut B: Digits) {
        // The implementation requires a non-empty remainder. Z is large enough
        // for both that and the quotient.
        let R = RWDigits::new_RWDigits(Z, 0, Digits::len(&raw mut B));
        let Q = RWDigits::op_add(&raw mut Z, Digits::len(&raw mut B));
        ProcessorImpl::DivideBarrett(processor, Q, R, A, B);
    }

    /// Hack: we don't need a second argument, but we need all of these functions
    /// to have the same signature, so we pass the scratch space there.
    #[inline]
    pub unsafe fn Invert(processor: *mut ProcessorImpl, Z: RWDigits, A: Digits, mut B: Digits) {
        let scratch = RWDigits::new(B.digits() as *mut usize, Digits::len(&raw mut B));
        ProcessorImpl::InvertBasecase(processor, Z, A, scratch);
    }

    #[inline]
    pub unsafe fn Newton(processor: *mut ProcessorImpl, Z: RWDigits, A: Digits, mut B: Digits) {
        let scratch = RWDigits::new(B.digits() as *mut usize, Digits::len(&raw mut B));
        ProcessorImpl::InvertNewton(processor, Z, A, scratch);
    }

    #[inline]
    pub unsafe fn Plot(this: *mut Self, base: isize, other: isize) {
        let percent: i32 = rt::f64_to_i32(100.0 * other as f64 / base as f64);
        let pos_bar: i32 = 50;
        let mut pos_star = percent.wrapping_sub(50).max(0);
        pos_star = pos_star.min(100);
        *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut (*this).line_, (*this).prev_pos_star_ as usize) =
            b' ' as i8;
        *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut (*this).line_, pos_bar as usize) = b'|' as i8;
        *<basic_string<i8>>::__Cr_op_index_usize_7901d(&raw mut (*this).line_, pos_star as usize) = b'*' as i8;
        (*this).prev_pos_star_ = pos_star;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runner {
    pub op_: Operation,
    pub test_: Test,
    pub error_: bool,
    pub runs_: i32,
    pub random_seed_: isize,
    pub rng_: RNG,
    pub processor_: __Cr_unique_ptr_3dab3<Processor, Processor_Destroyer>,
    pub platform_: *mut Platform,
}

impl rt::Destroy for Runner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Runner) { Runner::dtor(this) }
}

impl Runner {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_unique_ptr_3dab3::<Processor, Processor_Destroyer>::__Cr_dtor_7d814(&raw mut (*this).processor_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            op_: kNoOp,
            test_: 0,
            error_: false,
            runs_: 1,
            random_seed_: 314159265359,
            rng_: rt::zeroed!(RNG),
            processor_: __Cr_unique_ptr_3dab3::<Processor, Processor_Destroyer>::new_157(),
            platform_: std::ptr::null_mut::<Platform>(),
        }
    }

    #[inline]
    pub unsafe fn Initialize(this: *mut Self) {
        RNG::Initialize(&raw mut (*this).rng_, (*this).random_seed_);
        __Cr_unique_ptr_3dab3::<Processor, Processor_Destroyer>::reset_Processor_ptr(
            &raw mut (*this).processor_,
            Processor::New(rt::new_at(
                rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform,
                DefaultPlatform::new(),
            ) as *mut Platform),
        );
        (*this).platform_ = Processor::platform((*this).processor_.op_arrow());
    }

    #[inline]
    pub unsafe fn processor(this: *mut Self) -> *mut ProcessorImpl { (*this).processor_.get() as *mut ProcessorImpl }

    #[inline]
    pub unsafe fn Run(this: *mut Self) -> i32 {
        if (*this).op_ == kList {
            Self::ListTests(this);
        } else if (*this).op_ == kTest {
            Self::RunTest(this);
        } else if (*this).op_ == kNoOp {
            // Probably just --help, do nothing.
        } else if (*this).op_ == kThresholds {
            Self::RunThresholds(this);
        }
        0
    }

    #[inline]
    pub unsafe fn ListTests(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"barrett".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"burnikel".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"cachedmod".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"fft".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"fromstring".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"fromstring2".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"karatsuba".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"toom".as_ptr()), c"\n".as_ptr());
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cout.p(), c"tostring".as_ptr()), c"\n".as_ptr());
    }

    #[inline]
    pub unsafe fn AssertEquals(this: *mut Self, input1: Digits, input2: Digits, expected: Digits, actual: Digits) {
        if Compare(expected, actual) == 0 {
            return;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Input 1:  ".as_ptr()),
                    {
                        FormatHex(t_1.p(), input1);
                        t_1.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Input 2:  ".as_ptr()),
                    {
                        FormatHex(t_2.p(), input2);
                        t_2.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Expected: ".as_ptr()),
                    {
                        FormatHex(t_3.p(), expected);
                        t_3.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_4, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Actual:   ".as_ptr()),
                    {
                        FormatHex(t_4.p(), actual);
                        t_4.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        (*this).error_ = true;
    }

    #[inline]
    pub unsafe fn AssertEquals_i32(
        this: *mut Self,
        X: Digits,
        radix: i32,
        expected: *mut i8,
        expected_length: i32,
        actual: *mut i8,
        actual_length: i32,
    ) {
        if expected_length == actual_length
            && rt::memcmp(expected as *const rt::c_void, actual as *const rt::c_void, actual_length as usize) == 0
        {
            return;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Input:    ".as_ptr()),
                    {
                        FormatHex(t_1.p(), X);
                        t_1.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Radix:    ".as_ptr()), radix),
            c"\n".as_ptr(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Expected: ".as_ptr()),
                    {
                        <basic_string<i8>>::ctor_i8_ptr(
                            t_2.p(),
                            expected,
                            expected_length as usize,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Actual:   ".as_ptr()),
                    {
                        <basic_string<i8>>::ctor_i8_ptr(
                            t_3.p(),
                            actual,
                            actual_length as usize,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        (*this).error_ = true;
    }

    #[inline]
    pub unsafe fn AssertEquals_i8_ptr(
        this: *mut Self,
        input: *const i8,
        input_length: i32,
        radix: i32,
        expected: Digits,
        actual: Digits,
    ) {
        if Compare(expected, actual) == 0 {
            return;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Input:    ".as_ptr()),
                    {
                        <basic_string<i8>>::ctor_i8_ptr(
                            t_1.p(),
                            input,
                            input_length as usize,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Radix:    ".as_ptr()), radix),
            c"\n".as_ptr(),
        );
        {
            rt::temp!(t_2, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Expected: ".as_ptr()),
                    {
                        FormatHex(t_2.p(), expected);
                        t_2.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t_3, basic_string<i8>);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Actual:   ".as_ptr()),
                    {
                        FormatHex(t_3.p(), actual);
                        t_3.live()
                    },
                ),
                c"\n".as_ptr(),
            );
        }
        (*this).error_ = true;
    }

    #[inline]
    pub unsafe fn RunTest(this: *mut Self) -> i32 {
        let mut count: i32 = 0;
        if (*this).test_ == kBarrett {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestBarrett(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kBurnikel {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestBurnikel(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kCachedMod {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestCachedMod(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kFFT {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestFFT(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kFromString {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestFromString(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kFromStringBase2 {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestFromStringBase2(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kKaratsuba {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestKaratsuba(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kToom {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestToom(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        } else if (*this).test_ == kToString {
            let mut i: i32 = 0;
            while i < (*this).runs_ {
                Self::TestToString(this, &raw mut count);
                i = i.wrapping_add(1);
            }
        }
        if (*this).error_ {
            return 1;
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(cout.p(), count),
            c" tests run, no error reported.\n".as_ptr(),
        );
        0
    }

    #[inline]
    pub unsafe fn TestKaratsuba(this: *mut Self, count: *mut i32) {
        // Calling {MultiplyKaratsuba} directly is only valid if
        // left_size >= right_size and right_size >= kKaratsubaThreshold.
        let kMin = kKaratsubaThreshold;
        let kMax: u32 = 3 * kKaratsubaThreshold;
        let mut right_size = kMin;
        while right_size <= kMax {
            let mut left_size = right_size;
            while left_size <= kMax {
                {
                    let mut A = ScratchDigits::new(left_size, (*this).platform_);
                    let _A = rt::guard(&raw mut A);
                    let mut B = ScratchDigits::new(right_size, (*this).platform_);
                    let _B = rt::guard(&raw mut B);
                    let result_len = MultiplyResultLength(A.base.base, B.base.base);
                    let mut result = ScratchDigits::new(result_len, (*this).platform_);
                    let _result = rt::guard(&raw mut result);
                    let mut result_schoolbook = ScratchDigits::new(result_len, (*this).platform_);
                    let _result_schoolbook = rt::guard(&raw mut result_schoolbook);
                    Self::GenerateRandom(this, A.base);
                    Self::GenerateRandom(this, B.base);
                    ProcessorImpl::MultiplyKaratsuba(Self::processor(this), result.base, A.base.base, B.base.base);
                    MultiplySchoolbook(result_schoolbook.base, A.base.base, B.base.base);
                    Self::AssertEquals(this, A.base.base, B.base.base, result_schoolbook.base.base, result.base.base);
                    if (*this).error_ {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size = left_size.wrapping_add(1);
            }
            right_size = right_size.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestToom(this: *mut Self, count: *mut i32) {
        // {MultiplyToomCook} works fine even below the threshold, so we can
        // save some time by starting small.
        let kMin = kToomThreshold - 60;
        let kMax = kToomThreshold + 10;
        let mut right_size = kMin;
        while right_size <= kMax {
            let mut left_size = right_size;
            while left_size <= kMax {
                {
                    let mut A = ScratchDigits::new(left_size, (*this).platform_);
                    let _A = rt::guard(&raw mut A);
                    let mut B = ScratchDigits::new(right_size, (*this).platform_);
                    let _B = rt::guard(&raw mut B);
                    let result_len = MultiplyResultLength(A.base.base, B.base.base);
                    let mut result = ScratchDigits::new(result_len, (*this).platform_);
                    let _result = rt::guard(&raw mut result);
                    let mut result_karatsuba = ScratchDigits::new(result_len, (*this).platform_);
                    let _result_karatsuba = rt::guard(&raw mut result_karatsuba);
                    Self::GenerateRandom(this, A.base);
                    Self::GenerateRandom(this, B.base);
                    ProcessorImpl::MultiplyToomCook(Self::processor(this), result.base, A.base.base, B.base.base);
                    // Using Karatsuba as reference.
                    ProcessorImpl::MultiplyKaratsuba(
                        Self::processor(this),
                        result_karatsuba.base,
                        A.base.base,
                        B.base.base,
                    );
                    Self::AssertEquals(this, A.base.base, B.base.base, result_karatsuba.base.base, result.base.base);
                    if (*this).error_ {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size = left_size.wrapping_add(1);
            }
            right_size = right_size.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestFFT(this: *mut Self, count: *mut i32) {
        // Larger multiplications are slower, so to keep individual runs fast,
        // we test a few random samples. With build bots running 24/7, we'll
        // get decent coverage over time.
        let mut random_bits = RNG::NextUint64(&raw mut (*this).rng_);
        let min = kFftThreshold.wrapping_sub((random_bits & 511) as u32);
        random_bits >>= 10;
        let max = kFftThreshold.wrapping_add((random_bits & 1023) as u32);
        random_bits >>= 10;
        // If delta is too small, then this run gets too slow. If it happened
        // to be zero, we'd even loop forever!
        let delta = 10usize.wrapping_add(random_bits & 127) as u32;
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_u32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_u32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_u32(op_shl_char_traits_i8_i8_ptr(cout.p(), c"min ".as_ptr()), min),
                            c" max ".as_ptr(),
                        ),
                        max,
                    ),
                    c" delta ".as_ptr(),
                ),
                delta,
            ),
            c"\n".as_ptr(),
        );
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    let mut A = ScratchDigits::new(left_size, (*this).platform_);
                    let _A = rt::guard(&raw mut A);
                    let mut B = ScratchDigits::new(right_size, (*this).platform_);
                    let _B = rt::guard(&raw mut B);
                    let result_len = MultiplyResultLength(A.base.base, B.base.base);
                    let mut result = ScratchDigits::new(result_len, (*this).platform_);
                    let _result = rt::guard(&raw mut result);
                    let mut result_toom = ScratchDigits::new(result_len, (*this).platform_);
                    let _result_toom = rt::guard(&raw mut result_toom);
                    Self::GenerateRandom(this, A.base);
                    Self::GenerateRandom(this, B.base);
                    ProcessorImpl::MultiplyFFT(Self::processor(this), result.base, A.base.base, B.base.base);
                    // Using Toom-Cook as reference.
                    ProcessorImpl::MultiplyToomCook(Self::processor(this), result_toom.base, A.base.base, B.base.base);
                    Self::AssertEquals(this, A.base.base, B.base.base, result_toom.base.base, result.base.base);
                    if (*this).error_ {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size = left_size.wrapping_add(delta);
            }
            right_size = right_size.wrapping_add(delta);
        }
    }

    #[inline]
    pub unsafe fn TestBurnikel(this: *mut Self, count: *mut i32) {
        // Start small to save test execution time.
        let kMin = kBurnikelThreshold / 2;
        let kMax: u32 = 2 * kBurnikelThreshold;
        let mut right_size = kMin;
        while right_size <= kMax {
            let mut left_size = right_size;
            while left_size <= kMax {
                {
                    let mut A = ScratchDigits::new(left_size, (*this).platform_);
                    let _A = rt::guard(&raw mut A);
                    let mut B = ScratchDigits::new(right_size, (*this).platform_);
                    let _B = rt::guard(&raw mut B);
                    Self::GenerateRandom(this, A.base);
                    Self::GenerateRandom(this, B.base);
                    let quotient_len = DivideResultLength(A.base.base, B.base.base);
                    let remainder_len = right_size;
                    let mut quotient = ScratchDigits::new(quotient_len, (*this).platform_);
                    let _quotient = rt::guard(&raw mut quotient);
                    let mut quotient_schoolbook = ScratchDigits::new(quotient_len, (*this).platform_);
                    let _quotient_schoolbook = rt::guard(&raw mut quotient_schoolbook);
                    let mut remainder = ScratchDigits::new(remainder_len, (*this).platform_);
                    let _remainder = rt::guard(&raw mut remainder);
                    let mut remainder_schoolbook = ScratchDigits::new(remainder_len, (*this).platform_);
                    let _remainder_schoolbook = rt::guard(&raw mut remainder_schoolbook);
                    ProcessorImpl::DivideBurnikelZiegler(
                        Self::processor(this),
                        quotient.base,
                        remainder.base,
                        A.base.base,
                        B.base.base,
                    );
                    ProcessorImpl::DivideSchoolbook(
                        Self::processor(this),
                        &raw mut quotient_schoolbook.base,
                        &raw mut remainder_schoolbook.base,
                        &raw mut A.base.base,
                        &raw mut B.base.base,
                    );
                    Self::AssertEquals(
                        this,
                        A.base.base,
                        B.base.base,
                        quotient_schoolbook.base.base,
                        quotient.base.base,
                    );
                    Self::AssertEquals(
                        this,
                        A.base.base,
                        B.base.base,
                        remainder_schoolbook.base.base,
                        remainder.base.base,
                    );
                    if (*this).error_ {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size = left_size.wrapping_add(1);
            }
            right_size = right_size.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestCachedMod(this: *mut Self, count: *mut i32) {
        // We could support b_len == 1, but it's not relevant in practice and
        // the implementation would have to special-case it.
        let mut b_len: u32 = 2;
        while b_len <= 20 {
            {
                let mut B = ScratchDigits::new(b_len, (*this).platform_);
                let _B = rt::guard(&raw mut B);
                let mut R = ScratchDigits::new(b_len, (*this).platform_);
                let _R = rt::guard(&raw mut R);
                let mut R_exp = ScratchDigits::new(b_len, (*this).platform_);
                let _R_exp = rt::guard(&raw mut R_exp);
                Self::GenerateRandom(this, B.base);
                ProcessorImpl::CachedMod_MakeInverse(Self::processor(this), &raw mut B.base.base);
                // The length of the cached inverse determines the maximum {a_len} we
                // can handle.
                let mut a_len = b_len;
                while a_len <= 2u32.wrapping_mul(b_len) {
                    {
                        let mut A = ScratchDigits::new(a_len, (*this).platform_);
                        let _A = rt::guard(&raw mut A);
                        for _ in 0..200u32 {
                            Self::GenerateRandom(this, A.base);
                            Processor::CachedMod(
                                Self::processor(this) as *mut Processor,
                                &raw mut R.base,
                                &raw mut A.base.base,
                            );
                            let mut parts =
                                ModuloSmall(&raw mut R_exp.base, &raw mut A.base.base, &raw mut B.base.base);
                            let done = __Cr_get_T_610_8d36b::<bool, usize>(&raw mut parts);
                            if !*done {
                                Processor::ModuloLarge(
                                    Self::processor(this) as *mut Processor,
                                    &raw mut R_exp.base,
                                    &raw mut A.base.base,
                                    &raw mut B.base.base,
                                );
                            }
                            Self::AssertEquals(this, A.base.base, B.base.base, R_exp.base.base, R.base.base);
                            if (*this).error_ {
                                return;
                            }
                            *count = (*count).wrapping_add(1);
                        }
                    }
                    a_len = a_len.wrapping_add(1);
                }
            }
            b_len = b_len.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TestBarrett_Internal(this: *mut Self, left_size: u32, right_size: u32) {
        let mut A = ScratchDigits::new(left_size, (*this).platform_);
        let _A = rt::guard(&raw mut A);
        let mut B = ScratchDigits::new(right_size, (*this).platform_);
        let _B = rt::guard(&raw mut B);
        Self::GenerateRandom(this, A.base);
        Self::GenerateRandom(this, B.base);
        let mut quotient_len = DivideResultLength(A.base.base, B.base.base);
        // {DivideResultLength} doesn't expect to be called for sizes below
        // {kBarrettThreshold} (which we do here to save time), so we have to
        // manually adjust the allocated result length.
        if Digits::len(&raw mut B.base.base) < kBarrettThreshold {
            quotient_len = quotient_len.wrapping_add(1);
        }
        let remainder_len = right_size;
        let mut quotient = ScratchDigits::new(quotient_len, (*this).platform_);
        let _quotient = rt::guard(&raw mut quotient);
        let mut quotient_burnikel = ScratchDigits::new(quotient_len, (*this).platform_);
        let _quotient_burnikel = rt::guard(&raw mut quotient_burnikel);
        let mut remainder = ScratchDigits::new(remainder_len, (*this).platform_);
        let _remainder = rt::guard(&raw mut remainder);
        let mut remainder_burnikel = ScratchDigits::new(remainder_len, (*this).platform_);
        let _remainder_burnikel = rt::guard(&raw mut remainder_burnikel);
        ProcessorImpl::DivideBarrett(Self::processor(this), quotient.base, remainder.base, A.base.base, B.base.base);
        ProcessorImpl::DivideBurnikelZiegler(
            Self::processor(this),
            quotient_burnikel.base,
            remainder_burnikel.base,
            A.base.base,
            B.base.base,
        );
        Self::AssertEquals(this, A.base.base, B.base.base, quotient_burnikel.base.base, quotient.base.base);
        Self::AssertEquals(this, A.base.base, B.base.base, remainder_burnikel.base.base, remainder.base.base);
    }

    #[inline]
    pub unsafe fn TestBarrett(this: *mut Self, count: *mut i32) {
        // We pick a range around kBurnikelThreshold (instead of kBarrettThreshold)
        // to save test execution time.
        let kMin = kBurnikelThreshold / 2;
        let kMax: u32 = 2 * kBurnikelThreshold;
        // {DivideBarrett(A, B)} requires that A.len > B.len!
        let mut right_size = kMin;
        while right_size <= kMax {
            let mut left_size = right_size.wrapping_add(1);
            while left_size <= kMax {
                Self::TestBarrett_Internal(this, left_size, right_size);
                if (*this).error_ {
                    return;
                }
                *count = (*count).wrapping_add(1);
                left_size = left_size.wrapping_add(1);
            }
            right_size = right_size.wrapping_add(1);
        }
        // We also test one random large case.
        let mut random_bits = RNG::NextUint64(&raw mut (*this).rng_);
        let mut right_size = kBarrettThreshold.wrapping_add((random_bits & 0x3FF) as u32);
        random_bits >>= 10;
        let mut left_size = right_size.wrapping_add(1).wrapping_add((random_bits & 0x3FFF) as u32);
        random_bits >>= 14;
        Self::TestBarrett_Internal(this, left_size, right_size);
        if (*this).error_ {
            return;
        }
        *count = (*count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn TestToString(this: *mut Self, count: *mut i32) {
        let kMin = kToStringFastThreshold / 2;
        let kMax = kToStringFastThreshold * 2;
        for size in kMin..kMax {
            let mut X = ScratchDigits::new(size, (*this).platform_);
            let _X = rt::guard(&raw mut X);
            Self::GenerateRandom(this, X.base);
            let mut radix: i32 = 2;
            while radix <= 36 {
                {
                    let chars_required = ToStringResultLength(X.base.base, radix, false);
                    let mut result_len = chars_required;
                    let mut reference_len = chars_required;
                    let mut result = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(
                        result_len as usize,
                        0,
                    )) as *mut i8);
                    let _result = rt::guard(&raw mut result);
                    let mut reference = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(
                        reference_len as usize,
                        0,
                    )) as *mut i8);
                    let _reference = rt::guard(&raw mut reference);
                    ProcessorImpl::ToStringImpl(
                        Self::processor(this),
                        result.get(),
                        &raw mut result_len,
                        &raw mut X.base.base,
                        radix,
                        false,
                        true,
                    );
                    ProcessorImpl::ToStringImpl(
                        Self::processor(this),
                        reference.get(),
                        &raw mut reference_len,
                        &raw mut X.base.base,
                        radix,
                        false,
                        false,
                    );
                    Self::AssertEquals_i32(
                        this,
                        X.base.base,
                        radix,
                        reference.get(),
                        reference_len as i32,
                        result.get(),
                        result_len as i32,
                    );
                    if (*this).error_ {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                radix = radix.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn TestFromString(this: *mut Self, count: *mut i32) {
        let kMaxDigits: u32 = 1 << 20; // Any large-enough value will do.
        let kMin = kFromStringLargeThreshold / 2;
        let kMax = kFromStringLargeThreshold * 2;
        for size in kMin..kMax {
            // To keep test execution times low, test one random radix every time.
            // Generally, radixes 2 through 36 (inclusive) are supported; however
            // the functions {FromStringLarge} and {FromStringClassic} can't deal
            // with the data format that {Parse} creates for power-of-two radixes,
            // so we skip power-of-two radixes here (and test them separately below).
            // We round up the number of radixes in the list to 32 by padding with
            // 10, giving decimal numbers extra test coverage, and making it easy
            // to evenly map a random number into the index space.
            let radix_index = (RNG::NextUint64(&raw mut (*this).rng_) & 31) as i32;
            let radix = *(Runner_TestFromString_radixes.p() as *const u8).offset(radix_index as isize) as i32;
            let num_chars: i32 =
                rt::f64_to_i32(rt::math::round(size.wrapping_mul(kDigitBits as u32) as f64 / log2_i32_0(radix)));
            let mut chars =
                unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(num_chars as usize, 0)) as *mut i8);
            let _chars = rt::guard(&raw mut chars);
            Self::GenerateRandomString(this, chars.get(), num_chars, radix);
            let mut accumulator = FromStringAccumulator::new(kMaxDigits, (*this).platform_);
            let _accumulator = rt::guard(&raw mut accumulator);
            let mut ref_accumulator = FromStringAccumulator::new(kMaxDigits, (*this).platform_);
            let _ref_accumulator = rt::guard(&raw mut ref_accumulator);
            let start = chars.get() as *const i8;
            let end = chars.get().offset(num_chars as isize) as *const i8;
            FromStringAccumulator::Parse_const_i8_ptr(&raw mut accumulator, start, end, radix as usize);
            FromStringAccumulator::Parse_const_i8_ptr(&raw mut ref_accumulator, start, end, radix as usize);
            let mut result =
                ScratchDigits::new(FromStringAccumulator::ResultLength(&raw mut accumulator), (*this).platform_);
            let _result = rt::guard(&raw mut result);
            let mut reference =
                ScratchDigits::new(FromStringAccumulator::ResultLength(&raw mut ref_accumulator), (*this).platform_);
            let _reference = rt::guard(&raw mut reference);
            ProcessorImpl::FromStringLarge(Self::processor(this), result.base, &raw mut accumulator);
            ProcessorImpl::FromStringClassic(Self::processor(this), reference.base, &raw mut ref_accumulator);
            Self::AssertEquals_i8_ptr(this, start, num_chars, radix, result.base.base, reference.base.base);
            if (*this).error_ {
                return;
            }
            *count = (*count).wrapping_add(1);
        }
    }
}

/// To keep test execution times low, test one random radix every time.
/// Generally, radixes 2 through 36 (inclusive) are supported; however
/// the functions {FromStringLarge} and {FromStringClassic} can't deal
/// with the data format that {Parse} creates for power-of-two radixes,
/// so we skip power-of-two radixes here (and test them separately below).
/// We round up the number of radixes in the list to 32 by padding with
/// 10, giving decimal numbers extra test coverage, and making it easy
/// to evenly map a random number into the index space.
pub static Runner_TestFromString_radixes: rt::Const<[u8; 32]> = rt::Const::new([
    3, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 33, 34, 35, 36,
    10, 10,
]);

impl Runner {
    #[inline]
    pub unsafe fn TestFromStringBase2(this: *mut Self, count: *mut i32) {
        let kMaxDigits: u32 = 1 << 20; // Any large-enough value will do.
        let kMin: u32 = 1;
        let kMax: u32 = 100;
        for size in kMin..kMax {
            let mut X = ScratchDigits::new(size, (*this).platform_);
            let _X = rt::guard(&raw mut X);
            Self::GenerateRandom(this, X.base);
            let mut bits: i32 = 1;
            while bits <= 5 {
                {
                    let radix = 1i32.wrapping_shl(bits as u32) as u32;
                    let chars_required = ToStringResultLength(X.base.base, radix as i32, false);
                    let mut string_len = chars_required;
                    let mut chars = unique_ptr_i8_array::new_445(rt::operator_new(rt::array_size::<i8>(
                        string_len as usize,
                        0,
                    )) as *mut i8);
                    let _chars = rt::guard(&raw mut chars);
                    ProcessorImpl::ToStringImpl(
                        Self::processor(this),
                        chars.get(),
                        &raw mut string_len,
                        &raw mut X.base.base,
                        radix as i32,
                        false,
                        true,
                    );
                    // Fill any remaining allocated characters with garbage to test that
                    // too.
                    for i in string_len..chars_required {
                        *chars.__Cr_op_index_usize_const_49957(i as usize) = b'?' as i8;
                    }
                    let start = chars.get() as *const i8;
                    let end = start.offset(chars_required as isize);
                    let mut accumulator = FromStringAccumulator::new(kMaxDigits, (*this).platform_);
                    let _accumulator = rt::guard(&raw mut accumulator);
                    FromStringAccumulator::Parse_const_i8_ptr(&raw mut accumulator, start, end, radix as usize);
                    let mut result = ScratchDigits::new(
                        FromStringAccumulator::ResultLength(&raw mut accumulator),
                        (*this).platform_,
                    );
                    let _result = rt::guard(&raw mut result);
                    ProcessorImpl::FromString(Self::processor(this), result.base, &raw mut accumulator);
                    Self::AssertEquals_i8_ptr(
                        this,
                        start,
                        chars_required as i32,
                        radix as i32,
                        X.base.base,
                        result.base.base,
                    );
                    if (*this).error_ {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                bits = bits.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn RunThresholds(this: *mut Self) {
        op_shl_char_traits_i8_i8_ptr(cout.p(), c"Thresholds testing mode selected.\nThe plotted vertical line represents the performance of the respective\n\"smaller\" algorithm; the stars represent the relative performance of the\n\"larger\" algorithm. Less is better. So as threshold you want to pick the\nsize where the starry line crosses the vertical line towards the left.\n\n".as_ptr());
        rt::local!(runner, ThresholdRunner);
        ThresholdRunner::ctor(runner, Self::processor(this), &raw mut (*this).rng_);
        let _runner = rt::guard(runner);
        ThresholdRunner::Measure(runner, ThresholdRunner::kKaratsuba);
        ThresholdRunner::Measure(runner, ThresholdRunner::kBurnikel);
        ThresholdRunner::Measure(runner, ThresholdRunner::kToString);
        ThresholdRunner::Measure(runner, ThresholdRunner::kFromString);
        ThresholdRunner::Measure(runner, ThresholdRunner::kToom);
        ThresholdRunner::Measure(runner, ThresholdRunner::kFFT);
        ThresholdRunner::Measure(runner, ThresholdRunner::kNewton);
        ThresholdRunner::Measure(runner, ThresholdRunner::kBarrett);
    }

    #[inline]
    pub unsafe fn ParseInt_i32(this: *mut Self, s: *mut i8, out: *mut i32) -> bool {
        let mut end = std::ptr::null_mut::<i8>();
        if *s.add(0) == 0 {
            return false;
        }
        *__errno_location() = 0;
        let l = strtol(s, &raw mut end, 10);
        if *__errno_location() != 0 || *end != 0 || l > i32::MAX as isize || l < i32::MIN as isize {
            return false;
        }
        *out = l as i32;
        true
    }

    #[inline]
    pub unsafe fn ParseInt_isize(this: *mut Self, s: *mut i8, out: *mut isize) -> bool {
        let mut end = std::ptr::null_mut::<i8>();
        if *s.add(0) == 0 {
            return false;
        }
        *__errno_location() = 0;
        let l = strtol(s, &raw mut end, 10);
        if *__errno_location() != 0 || *end != 0 || l > isize::MAX || l < isize::MIN {
            return false;
        }
        *out = l;
        true
    }

    #[inline]
    pub unsafe fn ParseOptions(this: *mut Self, argc: i32, argv: *mut *mut i8) -> i32 {
        let mut i: i32 = 1;
        while i < argc {
            if strcmp(*argv.offset(i as isize), c"--list".as_ptr()) == 0 {
                (*this).op_ = kList;
            } else if strcmp(*argv.offset(i as isize), c"--help".as_ptr()) == 0
                || strcmp(*argv.offset(i as isize), c"-h".as_ptr()) == 0
            {
                PrintHelp(argv);
                return 0;
            } else if strcmp(*argv.offset(i as isize), c"--random-seed".as_ptr()) == 0
                || strcmp(*argv.offset(i as isize), c"--random_seed".as_ptr()) == 0
            {
                i = i.wrapping_add(1);
                if i == argc || !Self::ParseInt_isize(this, *argv.offset(i as isize), &raw mut (*this).random_seed_) {
                    return PrintHelp(argv);
                }
            } else if strncmp(*argv.offset(i as isize), c"--random-seed=".as_ptr(), 14) == 0
                || strncmp(*argv.offset(i as isize), c"--random_seed=".as_ptr(), 14) == 0
            {
                if !Self::ParseInt_isize(this, (*argv.offset(i as isize)).add(14), &raw mut (*this).random_seed_) {
                    return PrintHelp(argv);
                }
            } else if strcmp(*argv.offset(i as isize), c"--runs".as_ptr()) == 0 {
                i = i.wrapping_add(1);
                if i == argc || !Self::ParseInt_i32(this, *argv.offset(i as isize), &raw mut (*this).runs_) {
                    return PrintHelp(argv);
                }
            } else if strncmp(*argv.offset(i as isize), c"--runs=".as_ptr(), 7) == 0 {
                if !Self::ParseInt_i32(this, (*argv.offset(i as isize)).add(7), &raw mut (*this).runs_) {
                    return PrintHelp(argv);
                }
            } else if strncmp(*argv.offset(i as isize), c"--thresholds".as_ptr(), 12) == 0 {
                (*this).op_ = kThresholds;
            } else if strcmp(*argv.offset(i as isize), c"barrett".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kBarrett;
            } else if strcmp(*argv.offset(i as isize), c"burnikel".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kBurnikel;
            } else if strcmp(*argv.offset(i as isize), c"cachedmod".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kCachedMod;
            } else if strcmp(*argv.offset(i as isize), c"fft".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kFFT;
            } else if strcmp(*argv.offset(i as isize), c"fromstring".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kFromString;
            } else if strcmp(*argv.offset(i as isize), c"fromstring2".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kFromStringBase2;
            } else if strcmp(*argv.offset(i as isize), c"karatsuba".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kKaratsuba;
            } else if strcmp(*argv.offset(i as isize), c"toom".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kToom;
            } else if strcmp(*argv.offset(i as isize), c"tostring".as_ptr()) == 0 {
                (*this).op_ = kTest;
                (*this).test_ = kToString;
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(cerr.p(), c"Warning: ignored argument: ".as_ptr()),
                        *argv.offset(i as isize),
                    ),
                    c"\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        if (*this).op_ == kNoOp {
            // op is mandatory.
            return PrintHelp(argv);
        }
        0
    }

    #[inline]
    pub unsafe fn GenerateRandom(this: *mut Self, X: RWDigits) { GenerateRandom(&raw mut (*this).rng_, X); }

    #[inline]
    pub unsafe fn GenerateRandomString(this: *mut Self, mut str_: *mut i8, len: i32, radix: i32) {
        if len == 0 {
            return;
        }
        let mut random: usize = 0;
        let mut available_bits: i32 = 0;
        let char_bits = BitLength(radix.wrapping_sub(1));
        let char_mask = 1u32.wrapping_shl(char_bits as u32).wrapping_sub(1) as usize;
        for _ in 0..len {
            loop {
                if available_bits < char_bits {
                    random = RNG::NextUint64(&raw mut (*this).rng_);
                    available_bits = 64;
                }
                let next_char = (random & char_mask) as i32;
                random = random.wrapping_shr(char_bits as u32);
                available_bits = available_bits.wrapping_sub(char_bits);
                if next_char >= radix {
                    continue;
                }
                *str_ = *(kConversionChars.p() as *const i8).offset(next_char as isize);
                str_ = str_.add(1);
                break;
            }
        }
    }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    let mut runner = Runner::new();
    let _runner = rt::guard(&raw mut runner);
    let ret_ = Runner::ParseOptions(&raw mut runner, argc, argv);
    if ret_ != 0 {
        return ret_;
    }
    Runner::Initialize(&raw mut runner);
    Runner::Run(&raw mut runner)
}
