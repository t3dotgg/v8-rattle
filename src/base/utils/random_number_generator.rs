// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/utils/random-number-generator.cc, src/base/utils/random-number-generator.h

use crate::experimental::redline::base::json_parser::Construct;
use crate::lib::hash_table::{HashConstIteratorUsizeHashNodePtr, __hash_node};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::swap_ref;
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::bits::is_power_of_two_i32;
use crate::src::base::lazy_instance::LazyInstanceImplMutex;
use crate::src::base::logging::{check, check_ge_2, check_le, check_lt_3};
use crate::src::base::macros::bit_cast;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{Time, TimeTicks};
use crate::src::base::platform::wrappers::{fclose, fopen};

// -----------------------------------------------------------------------------
// RandomNumberGenerator

// This class is used to generate a stream of pseudo-random numbers. The class
// uses a 64-bit seed, which is passed through murmur_hash3 to create two 64-bit
// state values. This pair of state values is then used in xorshift128+.
// The resulting stream of pseudo-random numbers has a period length of 2^128-1.
// See Marsaglia: http://www.jstatsoft.org/v08/i14/paper
// And Vigna: http://vigna.di.unimi.it/ftp/papers/xorshiftplus.pdf
// NOTE: Any changes to the algorithm must be tested against TestU01.
//       Please find instructions for this in the internal repository.

// If two instances of RandomNumberGenerator are created with the same seed, and
// the same sequence of method calls is made for each, they will generate and
// return identical sequences of numbers.
// This class uses (probably) weak entropy by default, but it's sufficient,
// because it is the responsibility of the embedder to install an entropy source
// using v8::V8::set_entropy_source(), which provides reasonable entropy, see:
// https://code.google.com/p/v8/issues/detail?id=2905
// This class is neither reentrant nor threadsafe.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator {
    pub initial_seed: isize,
    pub state0: usize,
    pub state1: usize,
}

impl RandomNumberGenerator {
    #[inline]
    pub unsafe fn construct_with_seed(this: *mut Self, seed: isize) { Self::set_seed(this, seed); }

    /// Returns the next pseudorandom, uniformly distributed int value from this
    /// random number generator's sequence. The general contract of |next_int()| is
    /// that one int value is pseudorandomly generated and returned.
    /// All 2^32 possible integer values are produced with (approximately) equal
    /// probability.
    #[inline(always)]
    pub unsafe fn next_int(this: *mut Self) -> i32 { Self::next(this, 32) }

    /// Returns the next pseudorandom, uniformly distributed boolean value from
    /// this random number generator's sequence. The general contract of
    /// |NextBoolean()| is that one boolean value is pseudorandomly generated and
    /// returned. The values true and false are produced with (approximately) equal
    /// probability.
    #[inline(always)]
    pub unsafe fn next_bool(this: *mut Self) -> bool { Self::next(this, 1) != 0 }

    #[inline]
    pub unsafe fn initial_seed(this: *const Self) -> isize { (*this).initial_seed }

    /// LINT.IfChange(xorshift128)
    /// Static and exposed for external use.
    #[inline]
    pub unsafe fn to_double(random: usize) -> f64 {
        // Get a random [0,2**53) integer value (up to MAX_SAFE_INTEGER) by dropping
        // 11 bits of the state.
        let random_0_to_2_53 = (random >> 11) as f64;
        // Map this to [0,1) by division with 2**53.
        let _2_53: f64 = 9007199254740992.0;
        random_0_to_2_53 / _2_53
    }

    /// Static and exposed for external use.
    /// Generate random numbers using xorshift128+.
    #[inline]
    pub unsafe fn xor_shift128(state0: *mut usize, state1: *mut usize) -> usize {
        let mut s1 = *state0;
        let s0 = *state1;
        *state0 = s0;
        s1 ^= s1 << 23;
        s1 ^= s1 >> 17;
        s1 ^= s0;
        s1 ^= s0 >> 26;
        *state1 = s1;
        s0.wrapping_add(s1)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u32 { Self::next_int(this) as u32 }

    #[inline]
    pub unsafe fn min() -> u32 { 0 }
}

pub static ENTROPY_MUTEX: rt::Global<LazyInstanceImplMutex> = rt::Global::zeroed();

pub static ENTROPY_SOURCE: rt::Global<Option<unsafe fn(*mut u8, usize) -> bool>> = rt::Global::new(None);

impl RandomNumberGenerator {
    pub unsafe fn set_entropy_source(source: Option<unsafe fn(*mut u8, usize) -> bool>) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(ENTROPY_MUTEX.p())));
        *ENTROPY_SOURCE.p() = source;
    }

    pub unsafe fn construct(this: *mut Self) {
        // Check if embedder supplied an entropy source.
        {
            let _lock_guard =
                rt::scoped(LockGuard::<Mutex>::new(LazyInstanceImplMutex::pointer::<8>(ENTROPY_MUTEX.p())));
            if !(*ENTROPY_SOURCE.p()).is_none() {
                let mut seed: isize = 0;
                if rt::known(*ENTROPY_SOURCE.p())(&raw mut seed as *mut u8, size_of::<isize>()) {
                    Self::set_seed(this, seed);
                    return;
                }
            }
        }
        // Gather entropy from /dev/urandom if available.
        let fp = fopen(c"/dev/urandom".as_ptr(), c"rb".as_ptr());
        if !fp.is_null() {
            let mut seed: isize = 0;
            let n = fread(&raw mut seed as *mut rt::c_void, size_of::<isize>(), 1, fp);
            fclose(fp);
            if n == 1 {
                Self::set_seed(this, seed);
                return;
            }
        }
        // We cannot assume that random() or rand() were seeded
        // properly, so instead of relying on random() or rand(),
        // we just seed our PRNG using timing data as fallback.
        // This is weak entropy, but it's sufficient, because
        // it is the responsibility of the embedder to install
        // an entropy source using v8::V8::set_entropy_source(),
        // which provides reasonable entropy, see:
        // https://code.google.com/p/v8/issues/detail?id=2905
        let mut seed = Time::now_from_system_time().base.to_internal_value() << 24;
        seed ^= TimeTicks::now().base.to_internal_value();
        Self::set_seed(this, seed);
    }
}

impl Construct for RandomNumberGenerator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { RandomNumberGenerator::construct(this) }
}

impl RandomNumberGenerator {
    /// Returns a pseudorandom, uniformly distributed int value between 0
    /// (inclusive) and the specified max value (exclusive), drawn from this random
    /// number generator's sequence. The general contract of |next_int(int)| is that
    /// one int value in the specified range is pseudorandomly generated and
    /// returned. All max possible int values are produced with (approximately)
    /// equal probability.
    pub unsafe fn next_int_with_max(this: *mut Self, max: i32) -> i32 {
        // Fast path if max is a power of 2.
        if is_power_of_two_i32(max) {
            return ((max as isize * Self::next(this, 31) as isize) >> 31) as i32;
        }
        loop {
            let rnd = Self::next(this, 31);
            let val: i32 = rt::rem(rnd, max);
            if i32::MAX.wrapping_sub(rnd.wrapping_sub(val)) >= max.wrapping_sub(1) {
                return val;
            }
        }
    }

    /// Returns the next pseudorandom, uniformly distributed double value between
    /// 0.0 and 1.0 from this random number generator's sequence.
    /// The general contract of |next_double()| is that one double value, chosen
    /// (approximately) uniformly from the range 0.0 (inclusive) to 1.0
    /// (exclusive), is pseudorandomly generated and returned.
    pub unsafe fn next_double(this: *mut Self) -> f64 {
        Self::to_double(Self::xor_shift128(&raw mut (*this).state0, &raw mut (*this).state1))
    }

    /// Returns the next pseudorandom, uniformly distributed int64 value from this
    /// random number generator's sequence. The general contract of |next_int64()|
    /// is that one 64-bit int value is pseudorandomly generated and returned.
    /// All 2^64 possible integer values are produced with (approximately) equal
    /// probability.
    pub unsafe fn next_int64(this: *mut Self) -> isize {
        bit_cast::<usize, isize>(&Self::xor_shift128(&raw mut (*this).state0, &raw mut (*this).state1))
    }

    /// Fills the elements of a specified array of bytes with random numbers.
    pub unsafe fn next_bytes(this: *mut Self, buffer: *mut rt::c_void, buflen: usize) {
        for n in 0..buflen {
            *(buffer as *mut u8).add(n) = Self::next(this, 8) as u8;
        }
    }
}

pub unsafe fn complement_sample(
    ret: *mut VectorElementOfImplCorpusTypeAllocator,
    set: *const UnorderedSetUsize,
    max: usize,
) {
    *ret = VectorElementOfImplCorpusTypeAllocator::new();
    let _result = rt::guard(ret);
    VectorElementOfImplCorpusTypeAllocator::reserve_usize(ret, max.wrapping_sub(UnorderedSetUsize::size(set)));
    let mut i: usize = 0;
    while i < max {
        if UnorderedSetUsize::count(set, &raw const i) == 0 {
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(ret, i);
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

impl RandomNumberGenerator {
    /// Returns the next pseudorandom set of n unique uint64 values smaller than
    /// max.
    /// n must be less or equal to max.
    pub unsafe fn next_sample(ret: *mut VectorElementOfImplCorpusTypeAllocator, this: *mut Self, max: usize, n: usize) {
        check_le!(n, max, c"n <= max");
        if n == 0 {
            *ret = VectorElementOfImplCorpusTypeAllocator::new();
            return;
        }
        // Choose to select or exclude, whatever needs fewer generator calls.
        let smaller_part = max.wrapping_sub(n).min(n);
        rt::scoped!(UnorderedSetUsize, selected = UnorderedSetUsize::new());
        let mut counter: usize = 0;
        while UnorderedSetUsize::size(&raw const selected) != smaller_part && counter / 3 < smaller_part {
            let x: usize = rt::f64_to_usize(Self::next_double(this) * max as f64);
            check_lt_3!(x, max, c"x < max");
            UnorderedSetUsize::insert_x(&raw mut selected, &raw const x);
            counter = counter.wrapping_add(1);
        }
        if UnorderedSetUsize::size(&raw const selected) == smaller_part {
            if smaller_part != n {
                complement_sample(ret, &raw const selected, max);
                return;
            }
            VectorElementOfImplCorpusTypeAllocator::construct_with_first_first_2::<
                HashConstIteratorUsizeHashNodePtr,
                *mut __hash_node<usize, usize>,
            >(ret, UnorderedSetUsize::begin(&raw mut selected), UnorderedSetUsize::end(&raw mut selected));
            return;
        }
        // Failed to select numbers in smaller_part * 3 steps, try different approach.
        Self::next_sample_slow(ret, this, max, n, &raw const selected);
    }

    /// Returns the next pseudorandom set of n unique uint64 values smaller than
    /// max.
    /// n must be less or equal to max.
    /// max - |excluded| must be less or equal to n.
    ///
    /// Generates list of all possible values and removes random values from it
    /// until size reaches n.
    pub unsafe fn next_sample_slow(
        ret: *mut VectorElementOfImplCorpusTypeAllocator,
        this: *mut Self,
        max: usize,
        n: usize,
        excluded: *const UnorderedSetUsize,
    ) {
        check_ge_2!(max.wrapping_sub(UnorderedSetUsize::size(excluded)), n, c"max - excluded.size() >= n");
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, result = VectorElementOfImplCorpusTypeAllocator::new());
        VectorElementOfImplCorpusTypeAllocator::reserve_usize(
            &raw mut result,
            max.wrapping_sub(UnorderedSetUsize::size(excluded)),
        );
        let mut i: usize = 0;
        while i < max {
            if UnorderedSetUsize::count(excluded, &raw const i) == 0 {
                VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(&raw mut result, i);
            }
            i = i.wrapping_add(1);
        }
        // Decrease result vector until it contains values to select or exclude,
        // whatever needs fewer generator calls.
        let larger_part = max.wrapping_sub(n).max(n);
        // Excluded set may cause that initial result is already smaller than
        // larget_part.
        while VectorElementOfImplCorpusTypeAllocator::size(&raw const result) != larger_part
            && VectorElementOfImplCorpusTypeAllocator::size(&raw const result) > n
        {
            let x: usize = rt::f64_to_usize(
                Self::next_double(this) * VectorElementOfImplCorpusTypeAllocator::size(&raw const result) as f64,
            );
            check_lt_3!(x, VectorElementOfImplCorpusTypeAllocator::size(&raw const result), c"x < result.size()");
            swap_ref::<usize>(
                VectorElementOfImplCorpusTypeAllocator::index(&raw mut result, x),
                VectorElementOfImplCorpusTypeAllocator::back(&raw mut result),
            );
            VectorElementOfImplCorpusTypeAllocator::pop_back(&raw mut result);
        }
        if VectorElementOfImplCorpusTypeAllocator::size(&raw const result) != n {
            {
                rt::temp!(t, UnorderedSetUsize);
                UnorderedSetUsize::construct_with_first(
                    t.p(),
                    VectorElementOfImplCorpusTypeAllocator::begin(&raw mut result),
                    VectorElementOfImplCorpusTypeAllocator::end(&raw mut result),
                );
                complement_sample(ret, t.live(), max);
            }
            return;
        }
        *ret = VectorElementOfImplCorpusTypeAllocator::new_move(&raw mut result);
    }

    pub unsafe fn next(this: *mut Self, bits: i32) -> i32 {
        let random = Self::xor_shift128(&raw mut (*this).state0, &raw mut (*this).state1);
        random.wrapping_shr(64i32.wrapping_sub(bits) as u32) as i32
    }

    /// Override the current ssed.
    pub unsafe fn set_seed(this: *mut Self, seed: isize) {
        (*this).initial_seed = seed;
        (*this).state0 = Self::murmur_hash3(bit_cast::<isize, usize>(&raw const seed));
        (*this).state1 = Self::murmur_hash3(!(*this).state0);
        check!((*this).state0 != 0 || (*this).state1 != 0, c"state0_ != 0 || state1_ != 0");
    }

    // LINT.ThenChange(/src/builtins/math.tq:xorshift128)

    pub unsafe fn murmur_hash3(mut h: usize) -> usize {
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51AFD7ED558CCD);
        h ^= h >> 33;
        h = h.wrapping_mul(0xC4CEB9FE1A85EC53);
        h ^= h >> 33;
        h
    }
}
