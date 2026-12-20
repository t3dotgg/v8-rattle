// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/bigint/bigint-shell.cc

use crate::imports::{__errno_location, cerr, cout, get_current_time_nanos, strcmp, strncmp, strtol};
use crate::lib::memory::{UniquePtrI8Array, allocator, unique_ptr};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::string::{add_move_move, basic_string};
use crate::src::base::logging::check;
use crate::src::bigint::bigint::{
    BARRETT_THRESHOLD, BURNIKEL_THRESHOLD, DIGIT_BITS, DefaultPlatform, Digits, FFT_THRESHOLD,
    FROM_STRING_LARGE_THRESHOLD, FromStringAccumulator, KARATSUBA_THRESHOLD, NEWTON_INVERSION_THRESHOLD, Platform,
    Processor, ProcessorDestroyer, RWDigits, TOOM_THRESHOLD, TO_STRING_FAST_THRESHOLD, WritableDigitReference,
    bit_length, compare, count_leading_zeros, divide_result_length, modulo_small, multiply_result_length,
    multiply_schoolbook,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{invert_newton_scratch_space, left_shift};
use crate::src::bigint::tostring::to_string_result_length;
use crate::test_::common::copies::lib::math::log2;
use crate::third_party::libc__::src::src::string::to_string_usize;

pub unsafe fn print_help(argv: *mut *mut i8) -> i32 {
    print_str(
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_str(
                                        print_str(
                                            print_str(
                                                print_str(
                                                    print_str(
                                                        print_str(
                                                            print_str(cerr.p(), c"Usage:\n".as_ptr()),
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

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Operation {
    NoOp,
    List,
    Test,
    Thresholds,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Test {
    Barrett,
    Burnikel,
    CachedMod,
    FFT,
    FromString,
    FromStringBase2,
    Karatsuba,
    Toom,
    ToString,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RNG {
    pub state0: usize,
    pub state1: usize,
}

impl RNG {
    #[inline]
    pub unsafe fn initialize(this: *mut Self, seed: isize) {
        (*this).state0 = Self::murmur_hash3(seed as usize);
        (*this).state1 = Self::murmur_hash3(!(*this).state0);
        check!((*this).state0 != 0 || (*this).state1 != 0, c"state0_ != 0 || state1_ != 0");
    }

    #[inline]
    pub unsafe fn next_uint64(this: *mut Self) -> usize {
        Self::xor_shift128(&raw mut (*this).state0, &raw mut (*this).state1);
        (*this).state0.wrapping_add((*this).state1)
    }

    #[inline]
    pub unsafe fn xor_shift128(state0: *mut usize, state1: *mut usize) {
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
    pub unsafe fn murmur_hash3(mut h: usize) -> usize {
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51AFD7ED558CCD);
        h ^= h >> 33;
        h = h.wrapping_mul(0xC4CEB9FE1A85EC53);
        h ^= h >> 33;
        h
    }
}

/// Fills {chars} with {char_count} random decimal digits.
pub unsafe fn generate_random_decimal_digits(rng: *mut RNG, chars: *mut i8, char_count: u32) {
    let mut random: usize = 0;
    for i in 0..char_count {
        if random < 10 {
            random = RNG::next_uint64(rng);
        }
        *chars.offset(i as isize) = (b'0' as usize + random % 10) as i8;
        random /= 10;
    }
}

/// Fills {Z} with random bits, each bit independent from the others.
/// Useful for benchmarking.
pub unsafe fn generate_random_bits(rng: *mut RNG, mut z: RWDigits) {
    if size_of::<usize>() == 8 {
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut z.base) {
            let a = RNG::next_uint64(rng);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), a);
            i += 1;
        }
    } else {
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut z.base) {
            let random = RNG::next_uint64(rng);
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), random);
            if i + 1 < Digits::len(&raw mut z.base) {
                WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i + 1), random >> 32);
            }
            i = i.wrapping_add(2);
        }
    }
    // Special case: we don't want the MSD to be zero.
    while Digits::msd(&raw mut z.base) == 0 {
        let a = RNG::next_uint64(rng);
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut z, Digits::len(&raw mut z.base).wrapping_sub(1)),
            a,
        );
    }
}

/// Fills {Z} with random bits, prioritizing patterns that tend to flush out
/// bugs, i.e. large-ish sequences of all-zero or all-one bits.
pub unsafe fn generate_random(rng: *mut RNG, mut z: RWDigits) {
    if Digits::len(&raw mut z.base) == 0 {
        return;
    }
    let mode = (RNG::next_uint64(rng) & 3) as i32;
    if mode == 0 {
        generate_random_bits(rng, z);
        return;
    }
    if mode == 1 {
        // Generate a power of 2, with the lone 1-bit somewhere in the MSD.
        let bit_in_msd = (RNG::next_uint64(rng) % DIGIT_BITS as usize) as i32;
        WritableDigitReference::assign(
            &mut RWDigits::index(&raw mut z, Digits::len(&raw mut z.base).wrapping_sub(1)),
            1 << bit_in_msd,
        );
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut z.base).wrapping_sub(1) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), 0);
            i += 1;
        }
        return;
    }
    // For mode == 2 and mode == 3, generate a random number of 1-bits in the
    // MSD, aligned to the least-significant end.
    let bits_in_msd = (RNG::next_uint64(rng) % DIGIT_BITS as usize) as i32;
    let mut msd: usize = (1usize << bits_in_msd).wrapping_sub(1);
    if msd == 0 {
        msd = !0;
    }
    WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, Digits::len(&raw mut z.base).wrapping_sub(1)), msd);
    if mode == 2 {
        // The non-MSD digits are all 1-bits.
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut z.base).wrapping_sub(1) {
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), !0);
            i += 1;
        }
    } else {
        // mode == 3
        // Each non-MSD digit is either all ones or all zeros.
        let mut random: usize = 0;
        let mut random_bits: i32 = 0;
        let mut i: u32 = 0;
        while i < Digits::len(&raw mut z.base).wrapping_sub(1) {
            if random_bits == 0 {
                random = RNG::next_uint64(rng);
                random_bits = 64;
            }
            WritableDigitReference::assign(&mut RWDigits::index(&raw mut z, i), if (random & 1) != 0 { !0 } else { 0 });
            random >>= 1;
            random_bits = random_bits.wrapping_sub(1);
            i += 1;
        }
    }
}

pub const CHARS_PER_DIGIT: i32 = DIGIT_BITS / 4;

pub static CONVERSION_CHARS: rt::Const<[i8; 37]> = rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

pub unsafe fn format_hex(ret: *mut basic_string<i8>, mut x: Digits) {
    Digits::normalize(&raw mut x);
    if Digits::len(&raw mut x) == 0 {
        <basic_string<i8>>::construct_with_s(ret, c"0".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut msd = Digits::msd(&raw mut x);
    let msd_leading_zeros = count_leading_zeros(msd);
    let bit_length =
        Digits::len(&raw mut x).wrapping_mul(DIGIT_BITS as u32).wrapping_sub(msd_leading_zeros as u32) as usize;
    let chars = bit_length.wrapping_sub(1) / 4 + 1;
    if chars > 100000 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            add_move_move(
                t_3.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"<BigInt with ".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    to_string_usize(t_2.p(), bit_length);
                    t_2.live()
                },
            );
            add_move_move(ret, t_3.live(), {
                <basic_string<i8>>::construct_with_s(t_4.p(), c" bits>".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            });
        }
        return;
    }
    rt::scoped!(
        UniquePtrI8Array,
        result = UniquePtrI8Array::with_ptr(rt::operator_new(rt::array_size::<i8>(chars, 0)) as *mut i8)
    );
    for i in 0..chars {
        *result.index(i) = b'?' as i8;
    }
    // Print the number into the string, starting from the last position.
    let mut pos = (chars - 1) as i32;
    let mut i: u32 = 0;
    while i < Digits::len(&raw mut x).wrapping_sub(1) {
        let mut d = Digits::index(&raw mut x, i);
        for _ in 0..CHARS_PER_DIGIT {
            *result.index({
                let v = pos;
                pos = v.wrapping_sub(1);
                v
            } as usize) = *(CONVERSION_CHARS.p() as *const i8).add(d & 15);
            d = d >> 4;
        }
        i += 1;
    }
    while msd != 0 {
        *result.index({
            let v = pos;
            pos = v.wrapping_sub(1);
            v
        } as usize) = *(CONVERSION_CHARS.p() as *const i8).add(msd & 15);
        msd = msd >> 4;
    }
    check!(pos == -1, c"pos == -1");
    <basic_string<i8>>::construct_with_s_and_n(ret, result.get(), chars, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThresholdRunner {
    pub line: basic_string<i8>,
    pub prev_pos_star: i32,
    pub processor: *mut ProcessorImpl,
    pub rng: *mut RNG,
}

impl ThresholdRunner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).line); }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThresholdRunnerWhich {
    Karatsuba,
    Burnikel,
    ToString,
    FromString,
    Toom,
    FFT,
    Barrett,
    Newton,
}

impl ThresholdRunner {
    #[inline]
    pub unsafe fn construct(this: *mut Self, processor: *mut ProcessorImpl, rng: *mut RNG) {
        <basic_string<i8>>::construct_with_n(&raw mut (*this).line, 101, b' ' as i8, rt::zeroed!(allocator<i8>));
        (*this).prev_pos_star = 0;
        (*this).processor = processor;
        (*this).rng = rng;
    }

    #[inline]
    pub unsafe fn measure(this: *mut Self, which: ThresholdRunnerWhich) {
        rt::object!(basic_string<i8>, base_name = <basic_string<i8>>::construct());
        rt::object!(basic_string<i8>, other_name = <basic_string<i8>>::construct());
        let mut base: Option<unsafe fn(*mut ProcessorImpl, RWDigits, Digits, Digits)> = None;
        let mut other: Option<unsafe fn(*mut ProcessorImpl, RWDigits, Digits, Digits)> = None;
        let mut a_len_factor: u32 = 1; // 2 for divisions.
        let estimate: u32;
        match which {
            ThresholdRunnerWhich::Karatsuba => {
                estimate = KARATSUBA_THRESHOLD;
                base = Some(Self::schoolbook);
                other = Some(Self::karatsuba);
                <basic_string<i8>>::assign_str_2(base_name, c"Schoolbook".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Karatsuba".as_ptr());
            }
            ThresholdRunnerWhich::Burnikel => {
                a_len_factor = 2;
                estimate = BURNIKEL_THRESHOLD;
                base = Some(Self::divide_schoolbook);
                other = Some(Self::burnikel);
                <basic_string<i8>>::assign_str_2(base_name, c"Schoolbook".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Burnikel-Ziegler".as_ptr());
            }
            ThresholdRunnerWhich::ToString => {
                estimate = TO_STRING_FAST_THRESHOLD;
                <basic_string<i8>>::assign_str_2(base_name, c"Classic".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Fast ToString".as_ptr());
            }
            ThresholdRunnerWhich::FromString => {
                estimate = FROM_STRING_LARGE_THRESHOLD;
                <basic_string<i8>>::assign_str_2(base_name, c"Classic".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Large FromString".as_ptr());
            }
            ThresholdRunnerWhich::Toom => {
                estimate = TOOM_THRESHOLD;
                base = Some(Self::karatsuba);
                other = Some(Self::toom);
                <basic_string<i8>>::assign_str_2(base_name, c"Karatsuba".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Toom-Cook".as_ptr());
            }
            ThresholdRunnerWhich::FFT => {
                estimate = FFT_THRESHOLD;
                base = Some(Self::toom);
                other = Some(Self::fft);
                <basic_string<i8>>::assign_str_2(base_name, c"Toom-Cook".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"FFT".as_ptr());
            }
            ThresholdRunnerWhich::Barrett => {
                a_len_factor = 2;
                estimate = BARRETT_THRESHOLD;
                base = Some(Self::burnikel);
                other = Some(Self::barrett);
                <basic_string<i8>>::assign_str_2(base_name, c"Burnikel-Ziegler".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Barrett".as_ptr());
            }
            ThresholdRunnerWhich::Newton => {
                estimate = NEWTON_INVERSION_THRESHOLD;
                base = Some(Self::invert);
                other = Some(Self::newton);
                <basic_string<i8>>::assign_str_2(base_name, c"Invert".as_ptr());
                <basic_string<i8>>::assign_str_2(other_name, c"Newton".as_ptr());
            }
        }
        print_str(cout.p(), c"#########################################################\n".as_ptr());
        print_str(
            print_string(
                print_str(print_string(print_str(cout.p(), c"##  ".as_ptr()), base_name), c" vs. ".as_ptr()),
                other_name,
            ),
            c"\n".as_ptr(),
        );
        print_str(cout.p(), c"#########################################################\n".as_ptr());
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
        rt::scoped!(
            Storage,
            a_mem = Storage::new(
                2u32.wrapping_mul(max).wrapping_mul(a_len_factor),
                Processor::platform((*this).processor as *mut Processor)
            )
        );
        // V8_ADVANCED_BIGINT_ALGORITHMS
        let b_mem_size: u32 = if matches!(which, ThresholdRunnerWhich::Newton) {
            invert_newton_scratch_space(2u32.wrapping_mul(max))
        } else {
            2u32.wrapping_mul(max)
        };
        rt::scoped!(
            Storage,
            b_mem = Storage::new(b_mem_size, Processor::platform((*this).processor as *mut Processor))
        );
        // Multiplication needs 2 * size (where size <= 2 * max).
        // Division needs size + 1 for the quotient plus size for the remainder.
        rt::scoped!(
            Storage,
            z_mem = Storage::new(
                4u32.wrapping_mul(max).wrapping_add(1),
                Processor::platform((*this).processor as *mut Processor)
            )
        );
        // We can't simply use {to_string_result_length} because that wants to look
        // at specific Digits, whereas we preallocate for a maximum size. The
        // production code approximates lengths, so we add some slack.
        // {log2} will be constexpr in C++26.
        if BITS_PER_DECIMAL_DIGIT_GUARD.begin() {
            *BITS_PER_DECIMAL_DIGIT.start() = log2(10);
            BITS_PER_DECIMAL_DIGIT_GUARD.end();
        }
        let mut string_len: u32 = rt::f64_to_u32(
            rt::math::ceil(2u32.wrapping_mul(max).wrapping_mul(DIGIT_BITS as u32) as f64 / *BITS_PER_DECIMAL_DIGIT.p())
                + MEASURE_SLACK as f64,
        );
        let original_string_len = string_len;
        let string = rt::operator_new(rt::array_size::<i8>(string_len as usize, 0)) as *mut i8;
        let mut size = min;
        while size <= max {
            let mut a = RWDigits::new(Storage::get(&raw mut a_mem), size.wrapping_mul(a_len_factor));
            // V8_ADVANCED_BIGINT_ALGORITHMS
            let b_len: u32 =
                if matches!(which, ThresholdRunnerWhich::Newton) { invert_newton_scratch_space(size) } else { size };
            let b = RWDigits::new(Storage::get(&raw mut b_mem), b_len);
            let z = RWDigits::new(Storage::get(&raw mut z_mem), size.wrapping_mul(2).wrapping_add(1));
            let mut base_total: isize = 0;
            let mut other_total: isize = 0;
            let mut count: i32 = 0;
            while base_total < MIN_NS && other_total < MIN_NS && count < 1000 {
                if matches!(which, ThresholdRunnerWhich::FromString) {
                    let char_count: u32 = rt::f64_to_u32(rt::math::floor(
                        size.wrapping_mul(DIGIT_BITS as u32) as f64 / *BITS_PER_DECIMAL_DIGIT.p(),
                    ));
                    generate_random_decimal_digits((*this).rng, string, char_count);
                    {
                        let mut start = get_current_time_nanos();
                        rt::scoped!(
                            FromStringAccumulator,
                            acc = FromStringAccumulator::new(
                                2u32.wrapping_mul(max),
                                Processor::platform((*this).processor as *mut Processor)
                            )
                        );
                        FromStringAccumulator::parse_i8(&raw mut acc, string, string.offset(char_count as isize), 10);
                        ProcessorImpl::from_string_classic((*this).processor, z, &raw mut acc);
                        base_total = base_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    }
                    {
                        let mut start = get_current_time_nanos();
                        rt::scoped!(
                            FromStringAccumulator,
                            acc = FromStringAccumulator::new(
                                2u32.wrapping_mul(max),
                                Processor::platform((*this).processor as *mut Processor)
                            )
                        );
                        FromStringAccumulator::parse_i8(&raw mut acc, string, string.offset(char_count as isize), 10);
                        ProcessorImpl::from_string_large((*this).processor, z, &raw mut acc);
                        other_total = other_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    }
                    count += 1;
                    continue;
                }
                generate_random_bits((*this).rng, a);
                if matches!(which, ThresholdRunnerWhich::ToString) {
                    string_len = original_string_len;
                    let mut start = get_current_time_nanos();
                    ProcessorImpl::to_string_impl(
                        (*this).processor,
                        string,
                        &raw mut string_len,
                        &raw mut a.base,
                        10,
                        false,
                        false,
                    );
                    base_total = base_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    string_len = original_string_len;
                    start = get_current_time_nanos();
                    ProcessorImpl::to_string_impl(
                        (*this).processor,
                        string,
                        &raw mut string_len,
                        &raw mut a.base,
                        10,
                        false,
                        true,
                    );
                    other_total = other_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    count = count.wrapping_add(1);
                    continue;
                }
                if matches!(which, ThresholdRunnerWhich::Newton) {
                    let shift = count_leading_zeros(Digits::msd(&raw mut a.base));
                    if shift != 0 {
                        left_shift(a, a.base, shift);
                    }
                } else {
                    generate_random_bits((*this).rng, b);
                }
                let mut start = get_current_time_nanos();
                rt::known(base)((*this).processor, z, a.base, b.base);
                base_total = base_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                start = get_current_time_nanos();
                rt::known(other)((*this).processor, z, a.base, b.base);
                other_total = other_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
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
            Self::plot(this, base_total, other_total);
            let base_time: isize = rt::div(base_total, count as isize) / 1000;
            let other_time: isize = rt::div(other_total, count as isize) / 1000;
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_isize(
                            print_str(
                                print_string(
                                    print_str(
                                        basic_ostream::shl_isize(
                                            print_str(
                                                print_string(
                                                    print_str(
                                                        basic_ostream::shl_u32(
                                                            print_str(
                                                                print_string(cout.p(), &raw const (*this).line),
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
        print_str(
            basic_ostream::shl_u32(
                print_str(
                    basic_ostream::shl_u32(print_str(cout.p(), c"A good threshold would be between ".as_ptr()), lower),
                    c" and ".as_ptr(),
                ),
                upper,
            ),
            c".\n\n".as_ptr(),
        );
    }
}

/// We can't simply use {to_string_result_length} because that wants to look
/// at specific Digits, whereas we preallocate for a maximum size. The
/// production code approximates lengths, so we add some slack.
/// {log2} will be constexpr in C++26.
pub static BITS_PER_DECIMAL_DIGIT: rt::Late<f64> = rt::Late::zeroed();

pub static BITS_PER_DECIMAL_DIGIT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub const MEASURE_SLACK: u32 = 20;

pub const MIN_NS: isize = 100_000_000;

impl ThresholdRunner {
    #[inline]
    pub unsafe fn schoolbook(p1: *mut ProcessorImpl, z: RWDigits, a: Digits, b: Digits) {
        multiply_schoolbook(z, a, b);
    }

    #[inline]
    pub unsafe fn karatsuba(processor: *mut ProcessorImpl, z: RWDigits, a: Digits, b: Digits) {
        ProcessorImpl::multiply_karatsuba(processor, z, a, b);
    }

    #[inline]
    pub unsafe fn divide_schoolbook(processor: *mut ProcessorImpl, mut z: RWDigits, mut a: Digits, mut b: Digits) {
        let mut ignored_remainder = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        ProcessorImpl::divide_schoolbook(processor, &raw mut z, &raw mut ignored_remainder, &raw mut a, &raw mut b);
    }

    #[inline]
    pub unsafe fn burnikel(processor: *mut ProcessorImpl, z: RWDigits, a: Digits, b: Digits) {
        let ignored_remainder = RWDigits::new(std::ptr::null_mut::<usize>(), 0);
        ProcessorImpl::divide_burnikel_ziegler(processor, z, ignored_remainder, a, b);
    }

    #[inline]
    pub unsafe fn toom(processor: *mut ProcessorImpl, z: RWDigits, a: Digits, b: Digits) {
        ProcessorImpl::multiply_toom_cook(processor, z, a, b);
    }

    #[inline]
    pub unsafe fn fft(processor: *mut ProcessorImpl, z: RWDigits, a: Digits, b: Digits) {
        ProcessorImpl::multiply_fft(processor, z, a, b);
    }

    #[inline]
    pub unsafe fn barrett(processor: *mut ProcessorImpl, mut z: RWDigits, a: Digits, mut b: Digits) {
        // The implementation requires a non-empty remainder. Z is large enough
        // for both that and the quotient.
        let r = RWDigits::with_src(z, 0, Digits::len(&raw mut b));
        let q = RWDigits::add(&raw mut z, Digits::len(&raw mut b));
        ProcessorImpl::divide_barrett(processor, q, r, a, b);
    }

    /// Hack: we don't need a second argument, but we need all of these functions
    /// to have the same signature, so we pass the scratch space there.
    #[inline]
    pub unsafe fn invert(processor: *mut ProcessorImpl, z: RWDigits, a: Digits, mut b: Digits) {
        let scratch = RWDigits::new(b.digits() as *mut usize, Digits::len(&raw mut b));
        ProcessorImpl::invert_basecase(processor, z, a, scratch);
    }

    #[inline]
    pub unsafe fn newton(processor: *mut ProcessorImpl, z: RWDigits, a: Digits, mut b: Digits) {
        let scratch = RWDigits::new(b.digits() as *mut usize, Digits::len(&raw mut b));
        ProcessorImpl::invert_newton(processor, z, a, scratch);
    }

    #[inline]
    pub unsafe fn plot(this: *mut Self, base: isize, other: isize) {
        let percent: i32 = rt::f64_to_i32(100.0 * other as f64 / base as f64);
        let pos_bar: i32 = 50;
        let mut pos_star = percent.wrapping_sub(50).max(0);
        pos_star = pos_star.min(100);
        *<basic_string<i8>>::index_mut(&raw mut (*this).line, (*this).prev_pos_star as usize) = b' ' as i8;
        *<basic_string<i8>>::index_mut(&raw mut (*this).line, pos_bar as usize) = b'|' as i8;
        *<basic_string<i8>>::index_mut(&raw mut (*this).line, pos_star as usize) = b'*' as i8;
        (*this).prev_pos_star = pos_star;
    }
}

impl rt::Destroy for ThresholdRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThresholdRunner) { ThresholdRunner::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Runner {
    pub op: Operation,
    pub test: Test,
    pub error: bool,
    pub runs: i32,
    pub random_seed: isize,
    pub rng: RNG,
    pub processor: unique_ptr<Processor, ProcessorDestroyer>,
    pub platform: *mut Platform,
}

impl Runner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<Processor, ProcessorDestroyer>::destroy_4(&raw mut (*this).processor);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            op: Operation::NoOp,
            test: Test::Barrett,
            error: false,
            runs: 1,
            random_seed: 314159265359,
            rng: rt::zeroed!(RNG),
            processor: unique_ptr::<Processor, ProcessorDestroyer>::new(),
            platform: std::ptr::null_mut::<Platform>(),
        }
    }

    #[inline]
    pub unsafe fn initialize(this: *mut Self) {
        RNG::initialize(&raw mut (*this).rng, (*this).random_seed);
        unique_ptr::<Processor, ProcessorDestroyer>::reset_ptr_4(
            &raw mut (*this).processor,
            Processor::make(rt::new_at(
                rt::operator_new(size_of::<DefaultPlatform>()) as *mut DefaultPlatform,
                DefaultPlatform::new(),
            ) as *mut Platform),
        );
        (*this).platform = Processor::platform((*this).processor.arrow());
    }

    #[inline]
    pub unsafe fn processor(this: *mut Self) -> *mut ProcessorImpl { (*this).processor.get() as *mut ProcessorImpl }

    #[inline]
    pub unsafe fn run(this: *mut Self) -> i32 {
        if matches!((*this).op, Operation::List) {
            Self::list_tests(this);
        } else if matches!((*this).op, Operation::Test) {
            Self::run_test(this);
        } else if matches!((*this).op, Operation::NoOp) {
            // Probably just --help, do nothing.
        } else if matches!((*this).op, Operation::Thresholds) {
            Self::run_thresholds(this);
        }
        0
    }

    #[inline]
    pub unsafe fn list_tests(this: *mut Self) {
        print_str(print_str(cout.p(), c"barrett".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"burnikel".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"cachedmod".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"fft".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"fromstring".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"fromstring2".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"karatsuba".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"toom".as_ptr()), c"\n".as_ptr());
        print_str(print_str(cout.p(), c"tostring".as_ptr()), c"\n".as_ptr());
    }

    #[inline]
    pub unsafe fn assert_equals(this: *mut Self, input1: Digits, input2: Digits, expected: Digits, actual: Digits) {
        if compare(expected, actual) == 0 {
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Input 1:  ".as_ptr()), {
                    format_hex(t.p(), input1);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Input 2:  ".as_ptr()), {
                    format_hex(t.p(), input2);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Expected: ".as_ptr()), {
                    format_hex(t.p(), expected);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Actual:   ".as_ptr()), {
                    format_hex(t.p(), actual);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        (*this).error = true;
    }

    #[inline]
    pub unsafe fn assert_equals_i32(
        this: *mut Self,
        x: Digits,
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
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Input:    ".as_ptr()), {
                    format_hex(t.p(), x);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        print_str(basic_ostream::shl_i32(print_str(cerr.p(), c"Radix:    ".as_ptr()), radix), c"\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Expected: ".as_ptr()), {
                    <basic_string<i8>>::construct_with_s_and_n(
                        t.p(),
                        expected,
                        expected_length as usize,
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Actual:   ".as_ptr()), {
                    <basic_string<i8>>::construct_with_s_and_n(
                        t.p(),
                        actual,
                        actual_length as usize,
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        (*this).error = true;
    }

    #[inline]
    pub unsafe fn assert_equals_str(
        this: *mut Self,
        input: *const i8,
        input_length: i32,
        radix: i32,
        expected: Digits,
        actual: Digits,
    ) {
        if compare(expected, actual) == 0 {
            return;
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Input:    ".as_ptr()), {
                    <basic_string<i8>>::construct_with_s_and_n(
                        t.p(),
                        input,
                        input_length as usize,
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        print_str(basic_ostream::shl_i32(print_str(cerr.p(), c"Radix:    ".as_ptr()), radix), c"\n".as_ptr());
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Expected: ".as_ptr()), {
                    format_hex(t.p(), expected);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_str(
                print_string(print_str(cerr.p(), c"Actual:   ".as_ptr()), {
                    format_hex(t.p(), actual);
                    t.live()
                }),
                c"\n".as_ptr(),
            );
        }
        (*this).error = true;
    }

    #[inline]
    pub unsafe fn run_test(this: *mut Self) -> i32 {
        let mut count: i32 = 0;
        if matches!((*this).test, Test::Barrett) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_barrett(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::Burnikel) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_burnikel(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::CachedMod) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_cached_mod(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::FFT) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_fft(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::FromString) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_from_string(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::FromStringBase2) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_from_string_base2(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::Karatsuba) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_karatsuba(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::Toom) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_toom(this, &raw mut count);
                i += 1;
            }
        } else if matches!((*this).test, Test::ToString) {
            let mut i: i32 = 0;
            while i < (*this).runs {
                Self::test_to_string(this, &raw mut count);
                i += 1;
            }
        }
        if (*this).error {
            return 1;
        }
        print_str(basic_ostream::shl_i32(cout.p(), count), c" tests run, no error reported.\n".as_ptr());
        0
    }

    #[inline]
    pub unsafe fn test_karatsuba(this: *mut Self, count: *mut i32) {
        // Calling {multiply_karatsuba} directly is only valid if
        // left_size >= right_size and right_size >= KARATSUBA_THRESHOLD.
        let min = KARATSUBA_THRESHOLD;
        let max: u32 = 3 * KARATSUBA_THRESHOLD;
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, (*this).platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, (*this).platform));
                    let result_len = multiply_result_length(a.base.base, b.base.base);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(result_len, (*this).platform));
                    rt::scoped!(ScratchDigits, result_schoolbook = ScratchDigits::new(result_len, (*this).platform));
                    Self::generate_random(this, a.base);
                    Self::generate_random(this, b.base);
                    ProcessorImpl::multiply_karatsuba(Self::processor(this), result.base, a.base.base, b.base.base);
                    multiply_schoolbook(result_schoolbook.base, a.base.base, b.base.base);
                    Self::assert_equals(this, a.base.base, b.base.base, result_schoolbook.base.base, result.base.base);
                    if (*this).error {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size += 1;
            }
            right_size += 1;
        }
    }

    #[inline]
    pub unsafe fn test_toom(this: *mut Self, count: *mut i32) {
        // {multiply_toom_cook} works fine even below the threshold, so we can
        // save some time by starting small.
        let min = TOOM_THRESHOLD - 60;
        let max = TOOM_THRESHOLD + 10;
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, (*this).platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, (*this).platform));
                    let result_len = multiply_result_length(a.base.base, b.base.base);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(result_len, (*this).platform));
                    rt::scoped!(ScratchDigits, result_karatsuba = ScratchDigits::new(result_len, (*this).platform));
                    Self::generate_random(this, a.base);
                    Self::generate_random(this, b.base);
                    ProcessorImpl::multiply_toom_cook(Self::processor(this), result.base, a.base.base, b.base.base);
                    // Using Karatsuba as reference.
                    ProcessorImpl::multiply_karatsuba(
                        Self::processor(this),
                        result_karatsuba.base,
                        a.base.base,
                        b.base.base,
                    );
                    Self::assert_equals(this, a.base.base, b.base.base, result_karatsuba.base.base, result.base.base);
                    if (*this).error {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size += 1;
            }
            right_size += 1;
        }
    }

    #[inline]
    pub unsafe fn test_fft(this: *mut Self, count: *mut i32) {
        // Larger multiplications are slower, so to keep individual runs fast,
        // we test a few random samples. With build bots running 24/7, we'll
        // get decent coverage over time.
        let mut random_bits = RNG::next_uint64(&raw mut (*this).rng);
        let min = FFT_THRESHOLD - (random_bits & 511) as u32;
        random_bits >>= 10;
        let max = FFT_THRESHOLD + (random_bits & 1023) as u32;
        random_bits >>= 10;
        // If delta is too small, then this run gets too slow. If it happened
        // to be zero, we'd even loop forever!
        let delta = (10 + (random_bits & 127)) as u32;
        print_str(
            basic_ostream::shl_u32(
                print_str(
                    basic_ostream::shl_u32(
                        print_str(
                            basic_ostream::shl_u32(print_str(cout.p(), c"min ".as_ptr()), min),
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
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, (*this).platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, (*this).platform));
                    let result_len = multiply_result_length(a.base.base, b.base.base);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(result_len, (*this).platform));
                    rt::scoped!(ScratchDigits, result_toom = ScratchDigits::new(result_len, (*this).platform));
                    Self::generate_random(this, a.base);
                    Self::generate_random(this, b.base);
                    ProcessorImpl::multiply_fft(Self::processor(this), result.base, a.base.base, b.base.base);
                    // Using Toom-Cook as reference.
                    ProcessorImpl::multiply_toom_cook(
                        Self::processor(this),
                        result_toom.base,
                        a.base.base,
                        b.base.base,
                    );
                    Self::assert_equals(this, a.base.base, b.base.base, result_toom.base.base, result.base.base);
                    if (*this).error {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size += delta;
            }
            right_size += delta;
        }
    }

    #[inline]
    pub unsafe fn test_burnikel(this: *mut Self, count: *mut i32) {
        // Start small to save test execution time.
        let min = BURNIKEL_THRESHOLD / 2;
        let max: u32 = 2 * BURNIKEL_THRESHOLD;
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, (*this).platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, (*this).platform));
                    Self::generate_random(this, a.base);
                    Self::generate_random(this, b.base);
                    let quotient_len = divide_result_length(a.base.base, b.base.base);
                    let remainder_len = right_size;
                    rt::scoped!(ScratchDigits, quotient = ScratchDigits::new(quotient_len, (*this).platform));
                    rt::scoped!(
                        ScratchDigits,
                        quotient_schoolbook = ScratchDigits::new(quotient_len, (*this).platform)
                    );
                    rt::scoped!(ScratchDigits, remainder = ScratchDigits::new(remainder_len, (*this).platform));
                    rt::scoped!(
                        ScratchDigits,
                        remainder_schoolbook = ScratchDigits::new(remainder_len, (*this).platform)
                    );
                    ProcessorImpl::divide_burnikel_ziegler(
                        Self::processor(this),
                        quotient.base,
                        remainder.base,
                        a.base.base,
                        b.base.base,
                    );
                    ProcessorImpl::divide_schoolbook(
                        Self::processor(this),
                        &raw mut quotient_schoolbook.base,
                        &raw mut remainder_schoolbook.base,
                        &raw mut a.base.base,
                        &raw mut b.base.base,
                    );
                    Self::assert_equals(
                        this,
                        a.base.base,
                        b.base.base,
                        quotient_schoolbook.base.base,
                        quotient.base.base,
                    );
                    Self::assert_equals(
                        this,
                        a.base.base,
                        b.base.base,
                        remainder_schoolbook.base.base,
                        remainder.base.base,
                    );
                    if (*this).error {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                left_size += 1;
            }
            right_size += 1;
        }
    }

    #[inline]
    pub unsafe fn test_cached_mod(this: *mut Self, count: *mut i32) {
        // We could support b_len == 1, but it's not relevant in practice and
        // the implementation would have to special-case it.
        let mut b_len: u32 = 2;
        while b_len <= 20 {
            {
                rt::scoped!(ScratchDigits, b = ScratchDigits::new(b_len, (*this).platform));
                rt::scoped!(ScratchDigits, r = ScratchDigits::new(b_len, (*this).platform));
                rt::scoped!(ScratchDigits, r_exp = ScratchDigits::new(b_len, (*this).platform));
                Self::generate_random(this, b.base);
                ProcessorImpl::cached_mod_make_inverse(Self::processor(this), &raw mut b.base.base);
                // The length of the cached inverse determines the maximum {a_len} we
                // can handle.
                let mut a_len = b_len;
                while a_len <= 2 * b_len {
                    {
                        rt::scoped!(ScratchDigits, a = ScratchDigits::new(a_len, (*this).platform));
                        for _ in 0..200u32 {
                            Self::generate_random(this, a.base);
                            Processor::cached_mod(
                                Self::processor(this) as *mut Processor,
                                &raw mut r.base,
                                &raw mut a.base.base,
                            );
                            let done =
                                modulo_small(&raw mut r_exp.base, &raw mut a.base.base, &raw mut b.base.base).first;
                            if !done {
                                Processor::modulo_large(
                                    Self::processor(this) as *mut Processor,
                                    &raw mut r_exp.base,
                                    &raw mut a.base.base,
                                    &raw mut b.base.base,
                                );
                            }
                            Self::assert_equals(this, a.base.base, b.base.base, r_exp.base.base, r.base.base);
                            if (*this).error {
                                return;
                            }
                            *count = (*count).wrapping_add(1);
                        }
                    }
                    a_len += 1;
                }
            }
            b_len += 1;
        }
    }

    #[inline]
    pub unsafe fn test_barrett_internal(this: *mut Self, left_size: u32, right_size: u32) {
        rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, (*this).platform));
        rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, (*this).platform));
        Self::generate_random(this, a.base);
        Self::generate_random(this, b.base);
        let mut quotient_len = divide_result_length(a.base.base, b.base.base);
        // {divide_result_length} doesn't expect to be called for sizes below
        // {BARRETT_THRESHOLD} (which we do here to save time), so we have to
        // manually adjust the allocated result length.
        if Digits::len(&raw mut b.base.base) < BARRETT_THRESHOLD {
            quotient_len = quotient_len.wrapping_add(1);
        }
        let remainder_len = right_size;
        rt::scoped!(ScratchDigits, quotient = ScratchDigits::new(quotient_len, (*this).platform));
        rt::scoped!(ScratchDigits, quotient_burnikel = ScratchDigits::new(quotient_len, (*this).platform));
        rt::scoped!(ScratchDigits, remainder = ScratchDigits::new(remainder_len, (*this).platform));
        rt::scoped!(ScratchDigits, remainder_burnikel = ScratchDigits::new(remainder_len, (*this).platform));
        ProcessorImpl::divide_barrett(Self::processor(this), quotient.base, remainder.base, a.base.base, b.base.base);
        ProcessorImpl::divide_burnikel_ziegler(
            Self::processor(this),
            quotient_burnikel.base,
            remainder_burnikel.base,
            a.base.base,
            b.base.base,
        );
        Self::assert_equals(this, a.base.base, b.base.base, quotient_burnikel.base.base, quotient.base.base);
        Self::assert_equals(this, a.base.base, b.base.base, remainder_burnikel.base.base, remainder.base.base);
    }

    #[inline]
    pub unsafe fn test_barrett(this: *mut Self, count: *mut i32) {
        // We pick a range around BURNIKEL_THRESHOLD (instead of BARRETT_THRESHOLD)
        // to save test execution time.
        let min = BURNIKEL_THRESHOLD / 2;
        let max: u32 = 2 * BURNIKEL_THRESHOLD;
        // {divide_barrett(A, B)} requires that A.len > B.len!
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size + 1;
            while left_size <= max {
                Self::test_barrett_internal(this, left_size, right_size);
                if (*this).error {
                    return;
                }
                *count = (*count).wrapping_add(1);
                left_size += 1;
            }
            right_size += 1;
        }
        // We also test one random large case.
        let mut random_bits = RNG::next_uint64(&raw mut (*this).rng);
        let mut right_size = BARRETT_THRESHOLD + (random_bits & 0x3FF) as u32;
        random_bits >>= 10;
        let mut left_size = right_size + 1 + (random_bits & 0x3FFF) as u32;
        random_bits >>= 14;
        Self::test_barrett_internal(this, left_size, right_size);
        if (*this).error {
            return;
        }
        *count = (*count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn test_to_string(this: *mut Self, count: *mut i32) {
        let min = TO_STRING_FAST_THRESHOLD / 2;
        let max = TO_STRING_FAST_THRESHOLD * 2;
        for size in min..max {
            rt::scoped!(ScratchDigits, x = ScratchDigits::new(size, (*this).platform));
            Self::generate_random(this, x.base);
            let mut radix: i32 = 2;
            while radix <= 36 {
                {
                    let chars_required = to_string_result_length(x.base.base, radix, false);
                    let mut result_len = chars_required;
                    let mut reference_len = chars_required;
                    rt::scoped!(
                        UniquePtrI8Array,
                        result = UniquePtrI8Array::with_ptr(rt::operator_new(rt::array_size::<i8>(
                            result_len as usize,
                            0
                        )) as *mut i8)
                    );
                    rt::scoped!(
                        UniquePtrI8Array,
                        reference = UniquePtrI8Array::with_ptr(rt::operator_new(rt::array_size::<i8>(
                            reference_len as usize,
                            0
                        )) as *mut i8)
                    );
                    ProcessorImpl::to_string_impl(
                        Self::processor(this),
                        result.get(),
                        &raw mut result_len,
                        &raw mut x.base.base,
                        radix,
                        false,
                        true,
                    );
                    ProcessorImpl::to_string_impl(
                        Self::processor(this),
                        reference.get(),
                        &raw mut reference_len,
                        &raw mut x.base.base,
                        radix,
                        false,
                        false,
                    );
                    Self::assert_equals_i32(
                        this,
                        x.base.base,
                        radix,
                        reference.get(),
                        reference_len as i32,
                        result.get(),
                        result_len as i32,
                    );
                    if (*this).error {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                radix += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_from_string(this: *mut Self, count: *mut i32) {
        let max_digits: u32 = 1 << 20; // Any large-enough value will do.
        let min = FROM_STRING_LARGE_THRESHOLD / 2;
        let max = FROM_STRING_LARGE_THRESHOLD * 2;
        for size in min..max {
            // To keep test execution times low, test one random radix every time.
            // Generally, radixes 2 through 36 (inclusive) are supported; however
            // the functions {from_string_large} and {from_string_classic} can't deal
            // with the data format that {Parse} creates for power-of-two radixes,
            // so we skip power-of-two radixes here (and test them separately below).
            // We round up the number of radixes in the list to 32 by padding with
            // 10, giving decimal numbers extra test coverage, and making it easy
            // to evenly map a random number into the index space.
            let radix_index = (RNG::next_uint64(&raw mut (*this).rng) & 31) as i32;
            let radix = *(TEST_FROM_STRING_RADIXES.p() as *const u8).offset(radix_index as isize) as i32;
            let num_chars: i32 = rt::f64_to_i32(rt::math::round((size * DIGIT_BITS as u32) as f64 / log2(radix)));
            rt::scoped!(
                UniquePtrI8Array,
                chars = UniquePtrI8Array::with_ptr(
                    rt::operator_new(rt::array_size::<i8>(num_chars as usize, 0)) as *mut i8
                )
            );
            Self::generate_random_string(this, chars.get(), num_chars, radix);
            rt::scoped!(FromStringAccumulator, accumulator = FromStringAccumulator::new(max_digits, (*this).platform));
            rt::scoped!(
                FromStringAccumulator,
                ref_accumulator = FromStringAccumulator::new(max_digits, (*this).platform)
            );
            let start = chars.get() as *const i8;
            let end = chars.get().offset(num_chars as isize) as *const i8;
            FromStringAccumulator::parse_str(&raw mut accumulator, start, end, radix as usize);
            FromStringAccumulator::parse_str(&raw mut ref_accumulator, start, end, radix as usize);
            rt::scoped!(
                ScratchDigits,
                result =
                    ScratchDigits::new(FromStringAccumulator::result_length(&raw mut accumulator), (*this).platform)
            );
            rt::scoped!(
                ScratchDigits,
                reference = ScratchDigits::new(
                    FromStringAccumulator::result_length(&raw mut ref_accumulator),
                    (*this).platform
                )
            );
            ProcessorImpl::from_string_large(Self::processor(this), result.base, &raw mut accumulator);
            ProcessorImpl::from_string_classic(Self::processor(this), reference.base, &raw mut ref_accumulator);
            Self::assert_equals_str(this, start, num_chars, radix, result.base.base, reference.base.base);
            if (*this).error {
                return;
            }
            *count = (*count).wrapping_add(1);
        }
    }
}

/// To keep test execution times low, test one random radix every time.
/// Generally, radixes 2 through 36 (inclusive) are supported; however
/// the functions {from_string_large} and {from_string_classic} can't deal
/// with the data format that {Parse} creates for power-of-two radixes,
/// so we skip power-of-two radixes here (and test them separately below).
/// We round up the number of radixes in the list to 32 by padding with
/// 10, giving decimal numbers extra test coverage, and making it easy
/// to evenly map a random number into the index space.
pub static TEST_FROM_STRING_RADIXES: rt::Const<[u8; 32]> = rt::Const::new([
    3, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 33, 34, 35, 36,
    10, 10,
]);

impl Runner {
    #[inline]
    pub unsafe fn test_from_string_base2(this: *mut Self, count: *mut i32) {
        let max_digits: u32 = 1 << 20; // Any large-enough value will do.
        let min: u32 = 1;
        let max: u32 = 100;
        for size in min..max {
            rt::scoped!(ScratchDigits, x = ScratchDigits::new(size, (*this).platform));
            Self::generate_random(this, x.base);
            let mut bits: i32 = 1;
            while bits <= 5 {
                {
                    let radix = 1i32.wrapping_shl(bits as u32) as u32;
                    let chars_required = to_string_result_length(x.base.base, radix as i32, false);
                    let mut string_len = chars_required;
                    rt::scoped!(
                        UniquePtrI8Array,
                        chars = UniquePtrI8Array::with_ptr(rt::operator_new(rt::array_size::<i8>(
                            string_len as usize,
                            0
                        )) as *mut i8)
                    );
                    ProcessorImpl::to_string_impl(
                        Self::processor(this),
                        chars.get(),
                        &raw mut string_len,
                        &raw mut x.base.base,
                        radix as i32,
                        false,
                        true,
                    );
                    // Fill any remaining allocated characters with garbage to test that
                    // too.
                    for i in string_len..chars_required {
                        *chars.index(i as usize) = b'?' as i8;
                    }
                    let start = chars.get() as *const i8;
                    let end = start.offset(chars_required as isize);
                    rt::scoped!(
                        FromStringAccumulator,
                        accumulator = FromStringAccumulator::new(max_digits, (*this).platform)
                    );
                    FromStringAccumulator::parse_str(&raw mut accumulator, start, end, radix as usize);
                    rt::scoped!(
                        ScratchDigits,
                        result = ScratchDigits::new(
                            FromStringAccumulator::result_length(&raw mut accumulator),
                            (*this).platform
                        )
                    );
                    ProcessorImpl::from_string(Self::processor(this), result.base, &raw mut accumulator);
                    Self::assert_equals_str(
                        this,
                        start,
                        chars_required as i32,
                        radix as i32,
                        x.base.base,
                        result.base.base,
                    );
                    if (*this).error {
                        return;
                    }
                    *count = (*count).wrapping_add(1);
                }
                bits += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn run_thresholds(this: *mut Self) {
        print_str(cout.p(), c"Thresholds testing mode selected.\nThe plotted vertical line represents the performance of the respective\n\"smaller\" algorithm; the stars represent the relative performance of the\n\"larger\" algorithm. Less is better. So as threshold you want to pick the\nsize where the starry line crosses the vertical line towards the left.\n\n".as_ptr());
        rt::object!(runner = ThresholdRunner::construct(Self::processor(this), &raw mut (*this).rng));
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::Karatsuba);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::Burnikel);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::ToString);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::FromString);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::Toom);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::FFT);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::Newton);
        ThresholdRunner::measure(runner, ThresholdRunnerWhich::Barrett);
    }

    #[inline]
    pub unsafe fn parse_int_i32(this: *mut Self, s: *mut i8, out: *mut i32) -> bool {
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
    pub unsafe fn parse_int_isize(this: *mut Self, s: *mut i8, out: *mut isize) -> bool {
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
    pub unsafe fn parse_options(this: *mut Self, argc: i32, argv: *mut *mut i8) -> i32 {
        let mut i: i32 = 1;
        while i < argc {
            if strcmp(*argv.offset(i as isize), c"--list".as_ptr()) == 0 {
                (*this).op = Operation::List;
            } else if strcmp(*argv.offset(i as isize), c"--help".as_ptr()) == 0
                || strcmp(*argv.offset(i as isize), c"-h".as_ptr()) == 0
            {
                print_help(argv);
                return 0;
            } else if strcmp(*argv.offset(i as isize), c"--random-seed".as_ptr()) == 0
                || strcmp(*argv.offset(i as isize), c"--random_seed".as_ptr()) == 0
            {
                i = i.wrapping_add(1);
                if i == argc || !Self::parse_int_isize(this, *argv.offset(i as isize), &raw mut (*this).random_seed) {
                    return print_help(argv);
                }
            } else if strncmp(*argv.offset(i as isize), c"--random-seed=".as_ptr(), 14) == 0
                || strncmp(*argv.offset(i as isize), c"--random_seed=".as_ptr(), 14) == 0
            {
                if !Self::parse_int_isize(this, (*argv.offset(i as isize)).add(14), &raw mut (*this).random_seed) {
                    return print_help(argv);
                }
            } else if strcmp(*argv.offset(i as isize), c"--runs".as_ptr()) == 0 {
                i = i.wrapping_add(1);
                if i == argc || !Self::parse_int_i32(this, *argv.offset(i as isize), &raw mut (*this).runs) {
                    return print_help(argv);
                }
            } else if strncmp(*argv.offset(i as isize), c"--runs=".as_ptr(), 7) == 0 {
                if !Self::parse_int_i32(this, (*argv.offset(i as isize)).add(7), &raw mut (*this).runs) {
                    return print_help(argv);
                }
            } else if strncmp(*argv.offset(i as isize), c"--thresholds".as_ptr(), 12) == 0 {
                (*this).op = Operation::Thresholds;
            } else if strcmp(*argv.offset(i as isize), c"barrett".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::Barrett;
            } else if strcmp(*argv.offset(i as isize), c"burnikel".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::Burnikel;
            } else if strcmp(*argv.offset(i as isize), c"cachedmod".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::CachedMod;
            } else if strcmp(*argv.offset(i as isize), c"fft".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::FFT;
            } else if strcmp(*argv.offset(i as isize), c"fromstring".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::FromString;
            } else if strcmp(*argv.offset(i as isize), c"fromstring2".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::FromStringBase2;
            } else if strcmp(*argv.offset(i as isize), c"karatsuba".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::Karatsuba;
            } else if strcmp(*argv.offset(i as isize), c"toom".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::Toom;
            } else if strcmp(*argv.offset(i as isize), c"tostring".as_ptr()) == 0 {
                (*this).op = Operation::Test;
                (*this).test = Test::ToString;
            } else {
                print_str(
                    print_str(print_str(cerr.p(), c"Warning: ignored argument: ".as_ptr()), *argv.offset(i as isize)),
                    c"\n".as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        if matches!((*this).op, Operation::NoOp) {
            // op is mandatory.
            return print_help(argv);
        }
        0
    }

    #[inline]
    pub unsafe fn generate_random(this: *mut Self, x: RWDigits) { generate_random(&raw mut (*this).rng, x); }

    #[inline]
    pub unsafe fn generate_random_string(this: *mut Self, mut str_: *mut i8, len: i32, radix: i32) {
        if len == 0 {
            return;
        }
        let mut random: usize = 0;
        let mut available_bits: i32 = 0;
        let char_bits = bit_length(radix.wrapping_sub(1));
        let char_mask = 1u32.wrapping_shl(char_bits as u32).wrapping_sub(1) as usize;
        for _ in 0..len {
            loop {
                if available_bits < char_bits {
                    random = RNG::next_uint64(&raw mut (*this).rng);
                    available_bits = 64;
                }
                let next_char = (random & char_mask) as i32;
                random = random.wrapping_shr(char_bits as u32);
                available_bits = available_bits.wrapping_sub(char_bits);
                if next_char >= radix {
                    continue;
                }
                *str_ = *(CONVERSION_CHARS.p() as *const i8).offset(next_char as isize);
                str_ = str_.add(1);
                break;
            }
        }
    }
}

impl rt::Destroy for Runner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Runner) { Runner::destroy(this) }
}

pub unsafe fn main_(argc: i32, argv: *mut *mut i8) -> i32 {
    rt::scoped!(Runner, runner = Runner::new());
    let ret_ = Runner::parse_options(&raw mut runner, argc, argv);
    if ret_ != 0 {
        return ret_;
    }
    Runner::initialize(&raw mut runner);
    Runner::run(&raw mut runner)
}
