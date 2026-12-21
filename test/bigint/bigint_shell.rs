// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/bigint/bigint-shell.cc

use crate::imports::{__errno_location, cerr, cout, get_current_time_nanos, strcmp, strncmp, strtol};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator, unique_ptr};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::string::{add_string_string, string};
use crate::src::base::logging::check;
use crate::src::bigint::bigint::{
    BARRETT_THRESHOLD, BURNIKEL_THRESHOLD, DIGIT_BITS, DefaultPlatform, Digits, FFT_THRESHOLD,
    FROM_STRING_LARGE_THRESHOLD, FromStringAccumulator, KARATSUBA_THRESHOLD, NEWTON_INVERSION_THRESHOLD, Platform,
    Processor, ProcessorDestroyer, RWDigits, TOOM_THRESHOLD, TO_STRING_FAST_THRESHOLD, bit_length, compare,
    count_leading_zeros, divide_result_length, modulo_small, multiply_result_length, multiply_schoolbook,
};
use crate::src::bigint::bigint_internal::{ProcessorImpl, ScratchDigits, Storage};
use crate::src::bigint::div_helpers::{invert_newton_scratch_space, left_shift};
use crate::src::bigint::tostring::to_string_result_length;
use crate::test_::common::copies::lib::math::log2;
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn print_help(argv: Ptr<Ptr<i8>>) -> i32 {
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
                                                        print_str(print_str(cerr.p(), c"Usage:\n".p()), *argv.add(0)),
                                                        c" --help\n".p(),
                                                    ),
                                                    c"    Print this help and exit.\n".p(),
                                                ),
                                                *argv.add(0),
                                            ),
                                            c" --list\n".p(),
                                        ),
                                        c"    List supported tests.\n".p(),
                                    ),
                                    *argv.add(0),
                                ),
                                c" <testname>\n".p(),
                            ),
                            c"    Run the specified test (see --list for a list).\n".p(),
                        ),
                        c"\nOptions when running tests:\n".p(),
                    ),
                    c"--random-seed R\n".p(),
                ),
                c"    Initialize the random number generator with this seed.\n".p(),
            ),
            c"--runs N\n".p(),
        ),
        c"    Repeat the test N times.\n".p(),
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
    pub unsafe fn initialize(&self, seed: isize) {
        self.m().state0 = Self::murmur_hash3(seed as usize);
        self.m().state1 = Self::murmur_hash3(!self.state0);
        check!(self.state0 != 0 || self.state1 != 0, c"state0_ != 0 || state1_ != 0");
    }

    #[inline]
    pub unsafe fn next_uint64(&self) -> usize {
        Self::xor_shift128(self.state0.p(), self.state1.p());
        self.state0.wrapping_add(self.state1)
    }

    #[inline]
    pub unsafe fn xor_shift128(state0: Ptr<usize>, state1: Ptr<usize>) {
        let mut s1 = *state0;
        let s0 = *state1;
        *state0.m() = s0;
        s1 ^= s1 << 23;
        s1 ^= s1 >> 17;
        s1 ^= s0;
        s1 ^= s0 >> 26;
        *state1.m() = s1;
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
pub unsafe fn generate_random_decimal_digits(rng: Ptr<RNG>, chars: Ptr<i8>, char_count: u32) {
    let mut random: usize = 0;
    for i in 0..char_count {
        if random < 10 {
            random = rng.next_uint64();
        }
        *chars.offset(i as isize).m() = (b'0' as usize + random % 10) as i8;
        random /= 10;
    }
}

/// Fills {Z} with random bits, each bit independent from the others.
/// Useful for benchmarking.
pub unsafe fn generate_random_bits(rng: Ptr<RNG>, z: RWDigits) {
    if size_of::<usize>() == 8 {
        let mut i: u32 = 0;
        while i < z.len() {
            let a = rng.next_uint64();
            Ptr::to(&mut z.index(i)).assign(a);
            i += 1;
        }
    } else {
        let mut i: u32 = 0;
        while i < z.len() {
            let random = rng.next_uint64();
            Ptr::to(&mut z.index(i)).assign(random);
            if i + 1 < z.len() {
                Ptr::to(&mut z.index(i + 1)).assign(random >> 32);
            }
            i = i.wrapping_add(2);
        }
    }
    // Special case: we don't want the MSD to be zero.
    while z.msd() == 0 {
        let a = rng.next_uint64();
        Ptr::to(&mut z.index(z.len().wrapping_sub(1))).assign(a);
    }
}

/// Fills {Z} with random bits, prioritizing patterns that tend to flush out
/// bugs, i.e. large-ish sequences of all-zero or all-one bits.
pub unsafe fn generate_random(rng: Ptr<RNG>, z: RWDigits) {
    if z.len() == 0 {
        return;
    }
    let mode = (rng.next_uint64() & 3) as i32;
    if mode == 0 {
        generate_random_bits(rng, z);
        return;
    }
    if mode == 1 {
        // Generate a power of 2, with the lone 1-bit somewhere in the MSD.
        let bit_in_msd = (rng.next_uint64() % DIGIT_BITS as usize) as i32;
        Ptr::to(&mut z.index(z.len().wrapping_sub(1))).assign(1 << bit_in_msd);
        let mut i: u32 = 0;
        while i < z.len().wrapping_sub(1) {
            Ptr::to(&mut z.index(i)).assign(0);
            i += 1;
        }
        return;
    }
    // For mode == 2 and mode == 3, generate a random number of 1-bits in the
    // MSD, aligned to the least-significant end.
    let bits_in_msd = (rng.next_uint64() % DIGIT_BITS as usize) as i32;
    let mut msd: usize = (1usize << bits_in_msd).wrapping_sub(1);
    if msd == 0 {
        msd = !0;
    }
    Ptr::to(&mut z.index(z.len().wrapping_sub(1))).assign(msd);
    if mode == 2 {
        // The non-MSD digits are all 1-bits.
        let mut i: u32 = 0;
        while i < z.len().wrapping_sub(1) {
            Ptr::to(&mut z.index(i)).assign(!0);
            i += 1;
        }
    } else {
        // mode == 3
        // Each non-MSD digit is either all ones or all zeros.
        let mut random: usize = 0;
        let mut random_bits: i32 = 0;
        let mut i: u32 = 0;
        while i < z.len().wrapping_sub(1) {
            if random_bits == 0 {
                random = rng.next_uint64();
                random_bits = 64;
            }
            Ptr::to(&mut z.index(i)).assign(if (random & 1) != 0 { !0 } else { 0 });
            random >>= 1;
            random_bits = random_bits.wrapping_sub(1);
            i += 1;
        }
    }
}

pub const CHARS_PER_DIGIT: i32 = DIGIT_BITS / 4;

pub static CONVERSION_CHARS: rt::Const<[i8; 37]> = rt::Const::new(rt::chars(b"0123456789abcdefghijklmnopqrstuvwxyz"));

pub unsafe fn format_hex(ret: Ptr<string>, x: Digits) {
    x.normalize();
    if x.len() == 0 {
        *ret.m() = string::with_value(c"0".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    let mut msd = x.msd();
    let msd_leading_zeros = count_leading_zeros(msd);
    let bit_length = x.len().wrapping_mul(DIGIT_BITS as u32).wrapping_sub(msd_leading_zeros as u32) as usize;
    let chars = bit_length.wrapping_sub(1) / 4 + 1;
    if chars > 100000 {
        {
            rt::scoped!(string, t = string::with_value(c"<BigInt with ".p(), rt::zeroed!(allocator<i8>)));
            rt::temp!(t_2, string);
            rt::object!(
                string,
                t_3 = add_string_string(t.p(), {
                    to_string_usize(t_2.p().raw(), bit_length);
                    t_2.live()
                })
            );
            rt::scoped!(string, t_4 = string::with_value(c" bits>".p(), rt::zeroed!(allocator<i8>)));
            add_string_string(ret, t_3, t_4.p());
        }
        return;
    }
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
        result = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
            rt::operator_new_array(rt::array_size::<i8>(chars, 0)).cast()
        )
    );
    for i in 0..chars {
        *result.index(i).m() = b'?' as i8;
    }
    // Print the number into the string, starting from the last position.
    let mut pos = (chars - 1) as i32;
    let mut i: u32 = 0;
    while i < x.len().wrapping_sub(1) {
        let mut d = x.index(i);
        for _ in 0..CHARS_PER_DIGIT {
            *result
                .index({
                    let v = pos;
                    pos = v.wrapping_sub(1);
                    v
                } as usize)
                .m() = *CONVERSION_CHARS.p().cast::<i8>().add(d & 15);
            d = d >> 4;
        }
        i += 1;
    }
    while msd != 0 {
        *result
            .index({
                let v = pos;
                pos = v.wrapping_sub(1);
                v
            } as usize)
            .m() = *CONVERSION_CHARS.p().cast::<i8>().add(msd & 15);
        msd = msd >> 4;
    }
    check!(pos == -1, c"pos == -1");
    *ret.m() = string::with_value_and_n(result.get(), chars, rt::zeroed!(allocator<i8>));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThresholdRunner {
    pub line: string,
    pub prev_pos_star: i32,
    pub processor: Ptr<ProcessorImpl>,
    pub rng: Ptr<RNG>,
}

impl ThresholdRunner {
    #[inline]
    pub unsafe fn destroy(&self) { self.line.destroy(); }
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
    pub unsafe fn new(processor: Ptr<ProcessorImpl>, rng: Ptr<RNG>) -> Self {
        Self { line: string::with_n(101, b' ' as i8, rt::zeroed!(allocator<i8>)), prev_pos_star: 0, processor, rng }
    }

    #[inline]
    pub unsafe fn measure(&self, which: ThresholdRunnerWhich) {
        rt::scoped!(string, base_name = string::new());
        rt::scoped!(string, other_name = string::new());
        let mut base: Option<unsafe fn(*mut ProcessorImpl, RWDigits, Digits, Digits)> = None;
        let mut other: Option<unsafe fn(*mut ProcessorImpl, RWDigits, Digits, Digits)> = None;
        let mut a_len_factor: u32 = 1; // 2 for divisions.
        let estimate: u32;
        match which {
            ThresholdRunnerWhich::Karatsuba => {
                estimate = KARATSUBA_THRESHOLD;
                base = Some(Self::schoolbook_plain);
                other = Some(Self::karatsuba_plain);
                base_name.assign_str_2(c"Schoolbook".p());
                other_name.assign_str_2(c"Karatsuba".p());
            }
            ThresholdRunnerWhich::Burnikel => {
                a_len_factor = 2;
                estimate = BURNIKEL_THRESHOLD;
                base = Some(Self::divide_schoolbook_plain);
                other = Some(Self::burnikel_plain);
                base_name.assign_str_2(c"Schoolbook".p());
                other_name.assign_str_2(c"Burnikel-Ziegler".p());
            }
            ThresholdRunnerWhich::ToString => {
                estimate = TO_STRING_FAST_THRESHOLD;
                base_name.assign_str_2(c"Classic".p());
                other_name.assign_str_2(c"Fast ToString".p());
            }
            ThresholdRunnerWhich::FromString => {
                estimate = FROM_STRING_LARGE_THRESHOLD;
                base_name.assign_str_2(c"Classic".p());
                other_name.assign_str_2(c"Large FromString".p());
            }
            ThresholdRunnerWhich::Toom => {
                estimate = TOOM_THRESHOLD;
                base = Some(Self::karatsuba_plain);
                other = Some(Self::toom_plain);
                base_name.assign_str_2(c"Karatsuba".p());
                other_name.assign_str_2(c"Toom-Cook".p());
            }
            ThresholdRunnerWhich::FFT => {
                estimate = FFT_THRESHOLD;
                base = Some(Self::toom_plain);
                other = Some(Self::fft_plain);
                base_name.assign_str_2(c"Toom-Cook".p());
                other_name.assign_str_2(c"FFT".p());
            }
            ThresholdRunnerWhich::Barrett => {
                a_len_factor = 2;
                estimate = BARRETT_THRESHOLD;
                base = Some(Self::burnikel_plain);
                other = Some(Self::barrett_plain);
                base_name.assign_str_2(c"Burnikel-Ziegler".p());
                other_name.assign_str_2(c"Barrett".p());
            }
            ThresholdRunnerWhich::Newton => {
                estimate = NEWTON_INVERSION_THRESHOLD;
                base = Some(Self::invert_plain);
                other = Some(Self::newton_plain);
                base_name.assign_str_2(c"Invert".p());
                other_name.assign_str_2(c"Newton".p());
            }
        }
        print_str(cout.p(), c"#########################################################\n".p());
        print_str(
            print_string(
                print_str(print_string(print_str(cout.p(), c"##  ".p()), base_name.p()), c" vs. ".p()),
                other_name.p(),
            ),
            c"\n".p(),
        );
        print_str(cout.p(), c"#########################################################\n".p());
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
            a_mem = Storage::new(2u32.wrapping_mul(max).wrapping_mul(a_len_factor), self.processor.platform())
        );
        // V8_ADVANCED_BIGINT_ALGORITHMS
        let b_mem_size: u32 = if matches!(which, ThresholdRunnerWhich::Newton) {
            invert_newton_scratch_space(2u32.wrapping_mul(max))
        } else {
            2u32.wrapping_mul(max)
        };
        rt::scoped!(Storage, b_mem = Storage::new(b_mem_size, self.processor.platform()));
        // Multiplication needs 2 * size (where size <= 2 * max).
        // Division needs size + 1 for the quotient plus size for the remainder.
        rt::scoped!(Storage, z_mem = Storage::new(4u32.wrapping_mul(max).wrapping_add(1), self.processor.platform()));
        // We can't simply use {to_string_result_length} because that wants to look
        // at specific Digits, whereas we preallocate for a maximum size. The
        // production code approximates lengths, so we add some slack.
        // {log2} will be constexpr in C++26.
        if BITS_PER_DECIMAL_DIGIT_GUARD.begin() {
            *BITS_PER_DECIMAL_DIGIT.start().m() = log2(10);
            BITS_PER_DECIMAL_DIGIT_GUARD.end();
        }
        let mut string_len: u32 = rt::f64_to_u32(
            rt::math::ceil(2u32.wrapping_mul(max).wrapping_mul(DIGIT_BITS as u32) as f64 / *BITS_PER_DECIMAL_DIGIT.p())
                + MEASURE_SLACK as f64,
        );
        let original_string_len = string_len;
        let string = rt::operator_new_array(rt::array_size::<i8>(string_len as usize, 0)).cast::<i8>();
        let mut size = min;
        while size <= max {
            let mut a = RWDigits::new(a_mem.get(), size.wrapping_mul(a_len_factor));
            // V8_ADVANCED_BIGINT_ALGORITHMS
            let b_len: u32 =
                if matches!(which, ThresholdRunnerWhich::Newton) { invert_newton_scratch_space(size) } else { size };
            let b = RWDigits::new(b_mem.get(), b_len);
            let z = RWDigits::new(z_mem.get(), size.wrapping_mul(2).wrapping_add(1));
            let mut base_total: isize = 0;
            let mut other_total: isize = 0;
            let mut count: i32 = 0;
            while base_total < MIN_NS && other_total < MIN_NS && count < 1000 {
                if matches!(which, ThresholdRunnerWhich::FromString) {
                    let char_count: u32 = rt::f64_to_u32(rt::math::floor(
                        size.wrapping_mul(DIGIT_BITS as u32) as f64 / *BITS_PER_DECIMAL_DIGIT.p(),
                    ));
                    generate_random_decimal_digits(self.rng, string, char_count);
                    {
                        let mut start = get_current_time_nanos();
                        rt::scoped!(
                            FromStringAccumulator,
                            acc = FromStringAccumulator::new(2u32.wrapping_mul(max), self.processor.platform())
                        );
                        acc.parse(string, string.offset(char_count as isize), 10);
                        self.processor.from_string_classic(z, acc.p());
                        base_total = base_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    }
                    {
                        let mut start = get_current_time_nanos();
                        rt::scoped!(
                            FromStringAccumulator,
                            acc = FromStringAccumulator::new(2u32.wrapping_mul(max), self.processor.platform())
                        );
                        acc.parse(string, string.offset(char_count as isize), 10);
                        self.processor.from_string_large(z, acc.p());
                        other_total = other_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    }
                    count += 1;
                    continue;
                }
                generate_random_bits(self.rng, a);
                if matches!(which, ThresholdRunnerWhich::ToString) {
                    string_len = original_string_len;
                    let mut start = get_current_time_nanos();
                    self.processor.to_string_impl(string, string_len.p(), a.base.p(), 10, false, false);
                    base_total = base_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    string_len = original_string_len;
                    start = get_current_time_nanos();
                    self.processor.to_string_impl(string, string_len.p(), a.base.p(), 10, false, true);
                    other_total = other_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                    count = count.wrapping_add(1);
                    continue;
                }
                if matches!(which, ThresholdRunnerWhich::Newton) {
                    let shift = count_leading_zeros(a.msd());
                    if shift != 0 {
                        left_shift(a, a.base, shift);
                    }
                } else {
                    generate_random_bits(self.rng, b);
                }
                let mut start = get_current_time_nanos();
                rt::known(base)(self.processor.raw(), z, a.base, b.base);
                base_total = base_total.wrapping_add(get_current_time_nanos().wrapping_sub(start));
                start = get_current_time_nanos();
                rt::known(other)(self.processor.raw(), z, a.base, b.base);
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
            self.plot(base_total, other_total);
            let base_time: isize = rt::div(base_total, count as isize) / 1000;
            let other_time: isize = rt::div(other_total, count as isize) / 1000;
            print_str(
                print_str(
                    print_str(
                        print_string(
                            print_str(
                                print_str(
                                    print_string(
                                        print_str(
                                            print_str(print_string(cout.p(), self.line.p()), c" size: ".p())
                                                .shl_u32(size),
                                            c" ".p(),
                                        ),
                                        base_name.p(),
                                    ),
                                    c": ".p(),
                                )
                                .shl_isize(base_time),
                                c" μs, ".p(),
                            ),
                            other_name.p(),
                        ),
                        c": ".p(),
                    )
                    .shl_isize(other_time),
                    c" μs (".p(),
                )
                .shl_i32(count),
                c" data points)\n".p(),
            );
            size = size.wrapping_add(delta);
        }
        print_str(
            print_str(print_str(cout.p(), c"A good threshold would be between ".p()).shl_u32(lower), c" and ".p())
                .shl_u32(upper),
            c".\n\n".p(),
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
    pub unsafe fn schoolbook(p1: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        multiply_schoolbook(z, a, b);
    }

    pub unsafe fn schoolbook_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::schoolbook(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn karatsuba(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        processor.multiply_karatsuba(z, a, b);
    }

    pub unsafe fn karatsuba_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::karatsuba(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn divide_schoolbook(processor: Ptr<ProcessorImpl>, mut z: RWDigits, mut a: Digits, mut b: Digits) {
        let mut ignored_remainder = RWDigits::new(Ptr::null(), 0);
        ProcessorImpl::divide_schoolbook(
            processor.raw(),
            z.p().raw(),
            ignored_remainder.p().raw(),
            a.p().raw(),
            b.p().raw(),
        );
    }

    pub unsafe fn divide_schoolbook_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::divide_schoolbook(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn burnikel(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        let ignored_remainder = RWDigits::new(Ptr::null(), 0);
        processor.divide_burnikel_ziegler(z, ignored_remainder, a, b);
    }

    pub unsafe fn burnikel_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::burnikel(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn toom(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        processor.multiply_toom_cook(z, a, b);
    }

    pub unsafe fn toom_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::toom(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn fft(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        processor.multiply_fft(z, a, b);
    }

    pub unsafe fn fft_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::fft(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn barrett(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        // The implementation requires a non-empty remainder. Z is large enough
        // for both that and the quotient.
        let r = RWDigits::with_src(z, 0, b.len());
        let q = z.add(b.len());
        processor.divide_barrett(q, r, a, b);
    }

    pub unsafe fn barrett_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::barrett(Ptr::new(p0), p1, p2, p3)
    }

    /// Hack: we don't need a second argument, but we need all of these functions
    /// to have the same signature, so we pass the scratch space there.
    #[inline]
    pub unsafe fn invert(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        let scratch = RWDigits::new(b.digits(), b.len());
        processor.invert_basecase(z, a, scratch);
    }

    pub unsafe fn invert_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::invert(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn newton(processor: Ptr<ProcessorImpl>, z: RWDigits, a: Digits, b: Digits) {
        let scratch = RWDigits::new(b.digits(), b.len());
        processor.invert_newton(z, a, scratch);
    }

    pub unsafe fn newton_plain(p0: *mut ProcessorImpl, p1: RWDigits, p2: Digits, p3: Digits) {
        Self::newton(Ptr::new(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn plot(&self, base: isize, other: isize) {
        let percent: i32 = rt::f64_to_i32(100.0 * other as f64 / base as f64);
        let pos_bar: i32 = 50;
        let mut pos_star = percent.wrapping_sub(50).max(0);
        pos_star = pos_star.min(100);
        *self.line.index_mut(self.prev_pos_star as usize).m() = b' ' as i8;
        *self.line.index_mut(pos_bar as usize).m() = b'|' as i8;
        *self.line.index_mut(pos_star as usize).m() = b'*' as i8;
        self.m().prev_pos_star = pos_star;
    }
}

impl rt::Destroy for ThresholdRunner {
    #[inline(always)]
    unsafe fn destroy(this: *mut ThresholdRunner) { ThresholdRunner::destroy(&*this) }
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
    pub platform: Ptr<Platform>,
}

impl Runner {
    #[inline]
    pub unsafe fn destroy(&self) { self.processor.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            op: Operation::NoOp,
            test: Test::Barrett,
            error: false,
            runs: 1,
            random_seed: 314159265359,
            rng: rt::zeroed!(RNG),
            processor: unique_ptr::new(),
            platform: Ptr::null(),
        }
    }

    #[inline]
    pub unsafe fn initialize(&self) {
        self.rng.initialize(self.random_seed);
        self.processor.reset(Processor::make(
            rt::new_at(
                rt::operator_new(size_of::<DefaultPlatform>()).cast::<DefaultPlatform>(),
                DefaultPlatform::new(),
            )
            .cast(),
        ));
        self.m().platform = self.processor.platform();
    }

    #[inline]
    pub unsafe fn processor(&self) -> Ptr<ProcessorImpl> { self.processor.get().cast() }

    #[inline]
    pub unsafe fn run(&self) -> i32 {
        if matches!(self.op, Operation::List) {
            self.list_tests();
        } else if matches!(self.op, Operation::Test) {
            self.run_test();
        } else if matches!(self.op, Operation::NoOp) {
            // Probably just --help, do nothing.
        } else if matches!(self.op, Operation::Thresholds) {
            self.run_thresholds();
            // DCHECK(false);  // Unreachable.
        }
        0
    }

    #[inline]
    pub unsafe fn list_tests(&self) {
        print_str(print_str(cout.p(), c"barrett".p()), c"\n".p());
        print_str(print_str(cout.p(), c"burnikel".p()), c"\n".p());
        print_str(print_str(cout.p(), c"cachedmod".p()), c"\n".p());
        print_str(print_str(cout.p(), c"fft".p()), c"\n".p());
        print_str(print_str(cout.p(), c"fromstring".p()), c"\n".p());
        print_str(print_str(cout.p(), c"fromstring2".p()), c"\n".p());
        print_str(print_str(cout.p(), c"karatsuba".p()), c"\n".p());
        print_str(print_str(cout.p(), c"toom".p()), c"\n".p());
        print_str(print_str(cout.p(), c"tostring".p()), c"\n".p());
    }

    #[inline]
    pub unsafe fn assert_equals(&self, input1: Digits, input2: Digits, expected: Digits, actual: Digits) {
        if compare(expected, actual) == 0 {
            return;
        }
        {
            let a = print_str(cerr.p(), c"Input 1:  ".p());
            rt::object!(string, t = format_hex(input1));
            print_str(print_string(a, t), c"\n".p());
        }
        {
            let a = print_str(cerr.p(), c"Input 2:  ".p());
            rt::object!(string, t = format_hex(input2));
            print_str(print_string(a, t), c"\n".p());
        }
        {
            let a = print_str(cerr.p(), c"Expected: ".p());
            rt::object!(string, t = format_hex(expected));
            print_str(print_string(a, t), c"\n".p());
        }
        {
            let a = print_str(cerr.p(), c"Actual:   ".p());
            rt::object!(string, t = format_hex(actual));
            print_str(print_string(a, t), c"\n".p());
        }
        self.m().error = true;
    }

    #[inline]
    pub unsafe fn assert_equals_i32(
        &self,
        x: Digits,
        radix: i32,
        expected: Ptr<i8>,
        expected_length: i32,
        actual: Ptr<i8>,
        actual_length: i32,
    ) {
        if expected_length == actual_length
            && rt::memcmp(expected.cast::<rt::c_void>(), actual.cast::<rt::c_void>(), actual_length as usize) == 0
        {
            return;
        }
        {
            let a = print_str(cerr.p(), c"Input:    ".p());
            rt::object!(string, t = format_hex(x));
            print_str(print_string(a, t), c"\n".p());
        }
        print_str(print_str(cerr.p(), c"Radix:    ".p()).shl_i32(radix), c"\n".p());
        print_str(
            print_string(
                print_str(cerr.p(), c"Expected: ".p()),
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        expected,
                        expected_length as usize,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            ),
            c"\n".p(),
        );
        print_str(
            print_string(
                print_str(cerr.p(), c"Actual:   ".p()),
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(
                        actual,
                        actual_length as usize,
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            ),
            c"\n".p(),
        );
        self.m().error = true;
    }

    #[inline]
    pub unsafe fn assert_equals_str(
        &self,
        input: Ptr<i8>,
        input_length: i32,
        radix: i32,
        expected: Digits,
        actual: Digits,
    ) {
        if compare(expected, actual) == 0 {
            return;
        }
        print_str(
            print_string(
                print_str(cerr.p(), c"Input:    ".p()),
                Ptr::to(
                    &mut rt::scoped(string::with_value_and_n(input, input_length as usize, rt::zeroed!(allocator<i8>)))
                        .0,
                ),
            ),
            c"\n".p(),
        );
        print_str(print_str(cerr.p(), c"Radix:    ".p()).shl_i32(radix), c"\n".p());
        {
            let a = print_str(cerr.p(), c"Expected: ".p());
            rt::object!(string, t = format_hex(expected));
            print_str(print_string(a, t), c"\n".p());
        }
        {
            let a = print_str(cerr.p(), c"Actual:   ".p());
            rt::object!(string, t = format_hex(actual));
            print_str(print_string(a, t), c"\n".p());
        }
        self.m().error = true;
    }

    #[inline]
    pub unsafe fn run_test(&self) -> i32 {
        let mut count: i32 = 0;
        if matches!(self.test, Test::Barrett) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_barrett(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::Burnikel) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_burnikel(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::CachedMod) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_cached_mod(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::FFT) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_fft(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::FromString) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_from_string(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::FromStringBase2) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_from_string_base2(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::Karatsuba) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_karatsuba(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::Toom) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_toom(count.p());
                i += 1;
            }
        } else if matches!(self.test, Test::ToString) {
            let mut i: i32 = 0;
            while i < self.runs {
                self.test_to_string(count.p());
                i += 1;
            }
            // DCHECK(false);  // Unreachable.
        }
        if self.error {
            return 1;
        }
        print_str(cout.p().shl_i32(count), c" tests run, no error reported.\n".p());
        0
    }

    #[inline]
    pub unsafe fn test_karatsuba(&self, count: Ptr<i32>) {
        // Calling {multiply_karatsuba} directly is only valid if
        // left_size >= right_size and right_size >= KARATSUBA_THRESHOLD.
        let min = KARATSUBA_THRESHOLD;
        let max: u32 = 3 * KARATSUBA_THRESHOLD;
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, self.platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, self.platform));
                    let result_len = multiply_result_length(a.base.base, b.base.base);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(result_len, self.platform));
                    rt::scoped!(ScratchDigits, result_schoolbook = ScratchDigits::new(result_len, self.platform));
                    self.generate_random(a.base);
                    self.generate_random(b.base);
                    self.processor().multiply_karatsuba(result.base, a.base.base, b.base.base);
                    multiply_schoolbook(result_schoolbook.base, a.base.base, b.base.base);
                    self.assert_equals(a.base.base, b.base.base, result_schoolbook.base.base, result.base.base);
                    if self.error {
                        return;
                    }
                    *count.m() = (*count).wrapping_add(1);
                }
                left_size += 1;
            }
            right_size += 1;
        }
    }

    #[inline]
    pub unsafe fn test_toom(&self, count: Ptr<i32>) {
        // {multiply_toom_cook} works fine even below the threshold, so we can
        // save some time by starting small.
        let min = TOOM_THRESHOLD - 60;
        let max = TOOM_THRESHOLD + 10;
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, self.platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, self.platform));
                    let result_len = multiply_result_length(a.base.base, b.base.base);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(result_len, self.platform));
                    rt::scoped!(ScratchDigits, result_karatsuba = ScratchDigits::new(result_len, self.platform));
                    self.generate_random(a.base);
                    self.generate_random(b.base);
                    self.processor().multiply_toom_cook(result.base, a.base.base, b.base.base);
                    // Using Karatsuba as reference.
                    self.processor().multiply_karatsuba(result_karatsuba.base, a.base.base, b.base.base);
                    self.assert_equals(a.base.base, b.base.base, result_karatsuba.base.base, result.base.base);
                    if self.error {
                        return;
                    }
                    *count.m() = (*count).wrapping_add(1);
                }
                left_size += 1;
            }
            right_size += 1;
        }
    }

    #[inline]
    pub unsafe fn test_fft(&self, count: Ptr<i32>) {
        // Larger multiplications are slower, so to keep individual runs fast,
        // we test a few random samples. With build bots running 24/7, we'll
        // get decent coverage over time.
        let mut random_bits = self.rng.next_uint64();
        let min = FFT_THRESHOLD - (random_bits & 511) as u32;
        random_bits >>= 10;
        let max = FFT_THRESHOLD + (random_bits & 1023) as u32;
        random_bits >>= 10;
        // If delta is too small, then this run gets too slow. If it happened
        // to be zero, we'd even loop forever!
        let delta = (10 + (random_bits & 127)) as u32;
        print_str(
            print_str(
                print_str(print_str(cout.p(), c"min ".p()).shl_u32(min), c" max ".p()).shl_u32(max),
                c" delta ".p(),
            )
            .shl_u32(delta),
            c"\n".p(),
        );
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, self.platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, self.platform));
                    let result_len = multiply_result_length(a.base.base, b.base.base);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(result_len, self.platform));
                    rt::scoped!(ScratchDigits, result_toom = ScratchDigits::new(result_len, self.platform));
                    self.generate_random(a.base);
                    self.generate_random(b.base);
                    self.processor().multiply_fft(result.base, a.base.base, b.base.base);
                    // Using Toom-Cook as reference.
                    self.processor().multiply_toom_cook(result_toom.base, a.base.base, b.base.base);
                    self.assert_equals(a.base.base, b.base.base, result_toom.base.base, result.base.base);
                    if self.error {
                        return;
                    }
                    *count.m() = (*count).wrapping_add(1);
                }
                left_size += delta;
            }
            right_size += delta;
        }
    }

    #[inline]
    pub unsafe fn test_burnikel(&self, count: Ptr<i32>) {
        // Start small to save test execution time.
        let min = BURNIKEL_THRESHOLD / 2;
        let max: u32 = 2 * BURNIKEL_THRESHOLD;
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size;
            while left_size <= max {
                {
                    rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, self.platform));
                    rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, self.platform));
                    self.generate_random(a.base);
                    self.generate_random(b.base);
                    let quotient_len = divide_result_length(a.base.base, b.base.base);
                    let remainder_len = right_size;
                    rt::scoped!(ScratchDigits, quotient = ScratchDigits::new(quotient_len, self.platform));
                    rt::scoped!(ScratchDigits, quotient_schoolbook = ScratchDigits::new(quotient_len, self.platform));
                    rt::scoped!(ScratchDigits, remainder = ScratchDigits::new(remainder_len, self.platform));
                    rt::scoped!(ScratchDigits, remainder_schoolbook = ScratchDigits::new(remainder_len, self.platform));
                    self.processor().divide_burnikel_ziegler(quotient.base, remainder.base, a.base.base, b.base.base);
                    ProcessorImpl::divide_schoolbook(
                        self.processor().raw(),
                        quotient_schoolbook.base.p().raw(),
                        remainder_schoolbook.base.p().raw(),
                        a.base.base.p().raw(),
                        b.base.base.p().raw(),
                    );
                    self.assert_equals(a.base.base, b.base.base, quotient_schoolbook.base.base, quotient.base.base);
                    self.assert_equals(a.base.base, b.base.base, remainder_schoolbook.base.base, remainder.base.base);
                    if self.error {
                        return;
                    }
                    *count.m() = (*count).wrapping_add(1);
                }
                left_size += 1;
            }
            right_size += 1;
        }
    }

    #[inline]
    pub unsafe fn test_cached_mod(&self, count: Ptr<i32>) {
        // We could support b_len == 1, but it's not relevant in practice and
        // the implementation would have to special-case it.
        let mut b_len: u32 = 2;
        while b_len <= 20 {
            {
                rt::scoped!(ScratchDigits, b = ScratchDigits::new(b_len, self.platform));
                rt::scoped!(ScratchDigits, r = ScratchDigits::new(b_len, self.platform));
                rt::scoped!(ScratchDigits, r_exp = ScratchDigits::new(b_len, self.platform));
                self.generate_random(b.base);
                self.processor().cached_mod_make_inverse(b.base.base.p());
                // The length of the cached inverse determines the maximum {a_len} we
                // can handle.
                let mut a_len = b_len;
                while a_len <= 2 * b_len {
                    {
                        rt::scoped!(ScratchDigits, a = ScratchDigits::new(a_len, self.platform));
                        for _ in 0..200u32 {
                            self.generate_random(a.base);
                            self.processor().cached_mod(r.base.p(), a.base.base.p());
                            let done = modulo_small(r_exp.base.p(), a.base.base.p(), b.base.base.p()).first;
                            if !done {
                                self.processor().modulo_large(r_exp.base.p(), a.base.base.p(), b.base.base.p());
                            }
                            self.assert_equals(a.base.base, b.base.base, r_exp.base.base, r.base.base);
                            if self.error {
                                return;
                            }
                            *count.m() = (*count).wrapping_add(1);
                        }
                    }
                    a_len += 1;
                }
            }
            b_len += 1;
        }
    }

    #[inline]
    pub unsafe fn test_barrett_internal(&self, left_size: u32, right_size: u32) {
        rt::scoped!(ScratchDigits, a = ScratchDigits::new(left_size, self.platform));
        rt::scoped!(ScratchDigits, b = ScratchDigits::new(right_size, self.platform));
        self.generate_random(a.base);
        self.generate_random(b.base);
        let mut quotient_len = divide_result_length(a.base.base, b.base.base);
        // {divide_result_length} doesn't expect to be called for sizes below
        // {BARRETT_THRESHOLD} (which we do here to save time), so we have to
        // manually adjust the allocated result length.
        if b.len() < BARRETT_THRESHOLD {
            quotient_len = quotient_len.wrapping_add(1);
        }
        let remainder_len = right_size;
        rt::scoped!(ScratchDigits, quotient = ScratchDigits::new(quotient_len, self.platform));
        rt::scoped!(ScratchDigits, quotient_burnikel = ScratchDigits::new(quotient_len, self.platform));
        rt::scoped!(ScratchDigits, remainder = ScratchDigits::new(remainder_len, self.platform));
        rt::scoped!(ScratchDigits, remainder_burnikel = ScratchDigits::new(remainder_len, self.platform));
        self.processor().divide_barrett(quotient.base, remainder.base, a.base.base, b.base.base);
        self.processor().divide_burnikel_ziegler(
            quotient_burnikel.base,
            remainder_burnikel.base,
            a.base.base,
            b.base.base,
        );
        self.assert_equals(a.base.base, b.base.base, quotient_burnikel.base.base, quotient.base.base);
        self.assert_equals(a.base.base, b.base.base, remainder_burnikel.base.base, remainder.base.base);
    }

    #[inline]
    pub unsafe fn test_barrett(&self, count: Ptr<i32>) {
        // We pick a range around BURNIKEL_THRESHOLD (instead of BARRETT_THRESHOLD)
        // to save test execution time.
        let min = BURNIKEL_THRESHOLD / 2;
        let max: u32 = 2 * BURNIKEL_THRESHOLD;
        // {divide_barrett(A, B)} requires that A.len > B.len!
        let mut right_size = min;
        while right_size <= max {
            let mut left_size = right_size + 1;
            while left_size <= max {
                self.test_barrett_internal(left_size, right_size);
                if self.error {
                    return;
                }
                *count.m() = (*count).wrapping_add(1);
                left_size += 1;
            }
            right_size += 1;
        }
        // We also test one random large case.
        let mut random_bits = self.rng.next_uint64();
        let mut right_size = BARRETT_THRESHOLD + (random_bits & 0x3FF) as u32;
        random_bits >>= 10;
        let mut left_size = right_size + 1 + (random_bits & 0x3FFF) as u32;
        random_bits >>= 14;
        self.test_barrett_internal(left_size, right_size);
        if self.error {
            return;
        }
        *count.m() = (*count).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn test_to_string(&self, count: Ptr<i32>) {
        let min = TO_STRING_FAST_THRESHOLD / 2;
        let max = TO_STRING_FAST_THRESHOLD * 2;
        for size in min..max {
            rt::scoped!(ScratchDigits, x = ScratchDigits::new(size, self.platform));
            self.generate_random(x.base);
            let mut radix: i32 = 2;
            while radix <= 36 {
                {
                    let chars_required = to_string_result_length(x.base.base, radix, false);
                    let mut result_len = chars_required;
                    let mut reference_len = chars_required;
                    rt::scoped!(
                        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                        result = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                            rt::operator_new_array(rt::array_size::<i8>(result_len as usize, 0)).cast()
                        )
                    );
                    rt::scoped!(
                        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                        reference = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                            rt::operator_new_array(rt::array_size::<i8>(reference_len as usize, 0)).cast()
                        )
                    );
                    self.processor().to_string_impl(result.get(), result_len.p(), x.base.base.p(), radix, false, true);
                    self.processor().to_string_impl(
                        reference.get(),
                        reference_len.p(),
                        x.base.base.p(),
                        radix,
                        false,
                        false,
                    );
                    self.assert_equals_i32(
                        x.base.base,
                        radix,
                        reference.get(),
                        reference_len as i32,
                        result.get(),
                        result_len as i32,
                    );
                    if self.error {
                        return;
                    }
                    *count.m() = (*count).wrapping_add(1);
                }
                radix += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn test_from_string(&self, count: Ptr<i32>) {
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
            let radix_index = (self.rng.next_uint64() & 31) as i32;
            let radix = *TEST_FROM_STRING_RADIXES.p().cast::<u8>().offset(radix_index as isize) as i32;
            let num_chars: i32 = rt::f64_to_i32(rt::math::round((size * DIGIT_BITS as u32) as f64 / log2(radix)));
            rt::scoped!(
                UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                chars = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                    rt::operator_new_array(rt::array_size::<i8>(num_chars as usize, 0)).cast()
                )
            );
            self.generate_random_string(chars.get(), num_chars, radix);
            rt::scoped!(FromStringAccumulator, accumulator = FromStringAccumulator::new(max_digits, self.platform));
            rt::scoped!(FromStringAccumulator, ref_accumulator = FromStringAccumulator::new(max_digits, self.platform));
            let start = chars.get();
            let end = chars.get().offset(num_chars as isize);
            accumulator.parse(start, end, radix as usize);
            ref_accumulator.parse(start, end, radix as usize);
            rt::scoped!(ScratchDigits, result = ScratchDigits::new(accumulator.result_length(), self.platform));
            rt::scoped!(ScratchDigits, reference = ScratchDigits::new(ref_accumulator.result_length(), self.platform));
            self.processor().from_string_large(result.base, accumulator.p());
            self.processor().from_string_classic(reference.base, ref_accumulator.p());
            self.assert_equals_str(start, num_chars, radix, result.base.base, reference.base.base);
            if self.error {
                return;
            }
            *count.m() = (*count).wrapping_add(1);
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
    pub unsafe fn test_from_string_base2(&self, count: Ptr<i32>) {
        let max_digits: u32 = 1 << 20; // Any large-enough value will do.
        let min: u32 = 1;
        let max: u32 = 100;
        for size in min..max {
            rt::scoped!(ScratchDigits, x = ScratchDigits::new(size, self.platform));
            self.generate_random(x.base);
            let mut bits: i32 = 1;
            while bits <= 5 {
                {
                    let radix = 1i32.wrapping_shl(bits as u32) as u32;
                    let chars_required = to_string_result_length(x.base.base, radix as i32, false);
                    let mut string_len = chars_required;
                    rt::scoped!(
                        UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
                        chars = UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(
                            rt::operator_new_array(rt::array_size::<i8>(string_len as usize, 0)).cast()
                        )
                    );
                    self.processor().to_string_impl(
                        chars.get(),
                        string_len.p(),
                        x.base.base.p(),
                        radix as i32,
                        false,
                        true,
                    );
                    // Fill any remaining allocated characters with garbage to test that
                    // too.
                    for i in string_len..chars_required {
                        *chars.index(i as usize).m() = b'?' as i8;
                    }
                    let start = chars.get();
                    let end = start.offset(chars_required as isize);
                    rt::scoped!(
                        FromStringAccumulator,
                        accumulator = FromStringAccumulator::new(max_digits, self.platform)
                    );
                    accumulator.parse(start, end, radix as usize);
                    rt::scoped!(ScratchDigits, result = ScratchDigits::new(accumulator.result_length(), self.platform));
                    self.processor().from_string(result.base, accumulator.p());
                    self.assert_equals_str(start, chars_required as i32, radix as i32, x.base.base, result.base.base);
                    if self.error {
                        return;
                    }
                    *count.m() = (*count).wrapping_add(1);
                }
                bits += 1;
            }
        }
    }

    #[inline]
    pub unsafe fn run_thresholds(&self) {
        print_str(cout.p(), c"Thresholds testing mode selected.\nThe plotted vertical line represents the performance of the respective\n\"smaller\" algorithm; the stars represent the relative performance of the\n\"larger\" algorithm. Less is better. So as threshold you want to pick the\nsize where the starry line crosses the vertical line towards the left.\n\n".p());
        rt::scoped!(ThresholdRunner, runner = ThresholdRunner::new(self.processor(), self.rng.p()));
        runner.measure(ThresholdRunnerWhich::Karatsuba);
        runner.measure(ThresholdRunnerWhich::Burnikel);
        runner.measure(ThresholdRunnerWhich::ToString);
        runner.measure(ThresholdRunnerWhich::FromString);
        runner.measure(ThresholdRunnerWhich::Toom);
        runner.measure(ThresholdRunnerWhich::FFT);
        runner.measure(ThresholdRunnerWhich::Newton);
        runner.measure(ThresholdRunnerWhich::Barrett);
    }

    #[inline]
    pub unsafe fn parse_int_i32(&self, s: Ptr<i8>, out: Ptr<i32>) -> bool {
        let mut end = Ptr::<i8>::null();
        if *s.add(0) == 0 {
            return false;
        }
        *__errno_location() = 0;
        let l = strtol(s.raw(), end.p().raw(), 10);
        if *__errno_location() != 0 || *end != 0 || l > i32::MAX as isize || l < i32::MIN as isize {
            return false;
        }
        *out.m() = l as i32;
        true
    }

    #[inline]
    pub unsafe fn parse_int_isize(&self, s: Ptr<i8>, out: Ptr<isize>) -> bool {
        let mut end = Ptr::<i8>::null();
        if *s.add(0) == 0 {
            return false;
        }
        *__errno_location() = 0;
        let l = strtol(s.raw(), end.p().raw(), 10);
        if *__errno_location() != 0 || *end != 0 || l > isize::MAX || l < isize::MIN {
            return false;
        }
        *out.m() = l;
        true
    }

    #[inline]
    pub unsafe fn parse_options(&self, argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
        let mut i: i32 = 1;
        while i < argc {
            if strcmp((*argv.offset(i as isize)).raw(), c"--list".as_ptr()) == 0 {
                self.m().op = Operation::List;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"--help".as_ptr()) == 0
                || strcmp((*argv.offset(i as isize)).raw(), c"-h".as_ptr()) == 0
            {
                print_help(argv);
                return 0;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"--random-seed".as_ptr()) == 0
                || strcmp((*argv.offset(i as isize)).raw(), c"--random_seed".as_ptr()) == 0
            {
                i = i.wrapping_add(1);
                if i == argc || !self.parse_int_isize(*argv.offset(i as isize), self.random_seed.p()) {
                    return print_help(argv);
                }
            } else if strncmp((*argv.offset(i as isize)).raw(), c"--random-seed=".as_ptr(), 14) == 0
                || strncmp((*argv.offset(i as isize)).raw(), c"--random_seed=".as_ptr(), 14) == 0
            {
                if !self.parse_int_isize((*argv.offset(i as isize)).add(14), self.random_seed.p()) {
                    return print_help(argv);
                }
            } else if strcmp((*argv.offset(i as isize)).raw(), c"--runs".as_ptr()) == 0 {
                i = i.wrapping_add(1);
                if i == argc || !self.parse_int_i32(*argv.offset(i as isize), self.runs.p()) {
                    return print_help(argv);
                }
            } else if strncmp((*argv.offset(i as isize)).raw(), c"--runs=".as_ptr(), 7) == 0 {
                if !self.parse_int_i32((*argv.offset(i as isize)).add(7), self.runs.p()) {
                    return print_help(argv);
                }
            } else if strncmp((*argv.offset(i as isize)).raw(), c"--thresholds".as_ptr(), 12) == 0 {
                self.m().op = Operation::Thresholds;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"barrett".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::Barrett;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"burnikel".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::Burnikel;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"cachedmod".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::CachedMod;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"fft".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::FFT;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"fromstring".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::FromString;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"fromstring2".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::FromStringBase2;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"karatsuba".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::Karatsuba;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"toom".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::Toom;
            } else if strcmp((*argv.offset(i as isize)).raw(), c"tostring".as_ptr()) == 0 {
                self.m().op = Operation::Test;
                self.m().test = Test::ToString;
            } else {
                print_str(
                    print_str(print_str(cerr.p(), c"Warning: ignored argument: ".p()), *argv.offset(i as isize)),
                    c"\n".p(),
                );
            }
            i = i.wrapping_add(1);
        }
        if matches!(self.op, Operation::NoOp) {
            // op is mandatory.
            return print_help(argv);
        }
        0
    }

    #[inline]
    pub unsafe fn generate_random(&self, x: RWDigits) { generate_random(self.rng.p(), x); }

    #[inline]
    pub unsafe fn generate_random_string(&self, mut str_: Ptr<i8>, len: i32, radix: i32) {
        rt::dcheck!(2 <= radix && radix <= 36);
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
                    random = self.rng.next_uint64();
                    available_bits = 64;
                }
                let next_char = (random & char_mask) as i32;
                random = random.wrapping_shr(char_bits as u32);
                available_bits = available_bits.wrapping_sub(char_bits);
                if next_char >= radix {
                    continue;
                }
                *str_.m() = *CONVERSION_CHARS.p().cast::<i8>().offset(next_char as isize);
                str_ = str_.add(1);
                break;
            }
        }
    }
}

impl rt::Destroy for Runner {
    #[inline(always)]
    unsafe fn destroy(this: *mut Runner) { Runner::destroy(&*this) }
}

pub unsafe fn main_(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    rt::scoped!(Runner, runner = Runner::new());
    let ret_ = runner.parse_options(argc, argv);
    if ret_ != 0 {
        return ret_;
    }
    runner.initialize();
    runner.run()
}
