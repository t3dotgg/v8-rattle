// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/utils/random-number-generator.cc, src/base/utils/random-number-generator.h

use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::unordered_set::unordered_set_usize;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::bits::IsPowerOfTwo_i32;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{CmpGEImpl_usize_usize, CmpLEImpl_usize_usize, CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{Time, TimeTicks};
use crate::src::base::platform::wrappers::{Fclose, Fopen};

pub static entropy_mutex: rt::Global<LazyMutex> = rt::Global::zeroed();

pub static entropy_source: rt::Global<Option<unsafe fn(*mut u8, usize) -> bool>> = rt::Global::new(None);

impl RandomNumberGenerator {
    pub unsafe fn SetEntropySource(source: Option<unsafe fn(*mut u8, usize) -> bool>) {
        let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(entropy_mutex.p())));
        *entropy_source.p() = source;
    }

    pub unsafe fn ctor(this: *mut Self) {
        // Check if embedder supplied an entropy source.
        {
            let _lock_guard = rt::scoped(LockGuard::<Mutex>::new(LazyMutex::base_Pointer_929a2(entropy_mutex.p())));
            if !(*entropy_source.p()).is_none() {
                let mut seed: isize = 0;
                if rt::known(*entropy_source.p())(&raw mut seed as *mut u8, size_of::<isize>()) {
                    Self::SetSeed(this, seed);
                    return;
                }
            }
        }
        // Gather entropy from /dev/urandom if available.
        let fp = Fopen(c"/dev/urandom".as_ptr(), c"rb".as_ptr());
        if !fp.is_null() {
            let mut seed: isize = 0;
            let n = fread(&raw mut seed as *mut rt::c_void, size_of::<isize>(), 1, fp);
            Fclose(fp);
            if n == 1 {
                Self::SetSeed(this, seed);
                return;
            }
        }
        // We cannot assume that random() or rand() were seeded
        // properly, so instead of relying on random() or rand(),
        // we just seed our PRNG using timing data as fallback.
        // This is weak entropy, but it's sufficient, because
        // it is the responsibility of the embedder to install
        // an entropy source using v8::V8::SetEntropySource(),
        // which provides reasonable entropy, see:
        // https://code.google.com/p/v8/issues/detail?id=2905
        let mut seed = Time::NowFromSystemTime().base.ToInternalValue() << 24;
        seed ^= TimeTicks::Now().base.ToInternalValue();
        Self::SetSeed(this, seed);
    }

    /// Returns a pseudorandom, uniformly distributed int value between 0
    /// (inclusive) and the specified max value (exclusive), drawn from this random
    /// number generator's sequence. The general contract of |NextInt(int)| is that
    /// one int value in the specified range is pseudorandomly generated and
    /// returned. All max possible int values are produced with (approximately)
    /// equal probability.
    pub unsafe fn NextInt_i32(this: *mut Self, max: i32) -> i32 {
        // Fast path if max is a power of 2.
        if IsPowerOfTwo_i32(max) {
            return ((max as isize).wrapping_mul(Self::Next(this, 31) as isize) >> 31) as i32;
        }
        loop {
            let rnd = Self::Next(this, 31);
            let val: i32 = rt::rem(rnd, max);
            if i32::MAX.wrapping_sub(rnd.wrapping_sub(val)) >= max.wrapping_sub(1) {
                return val;
            }
        }
    }

    /// Returns the next pseudorandom, uniformly distributed double value between
    /// 0.0 and 1.0 from this random number generator's sequence.
    /// The general contract of |NextDouble()| is that one double value, chosen
    /// (approximately) uniformly from the range 0.0 (inclusive) to 1.0
    /// (exclusive), is pseudorandomly generated and returned.
    pub unsafe fn NextDouble(this: *mut Self) -> f64 {
        Self::ToDouble(Self::XorShift128(&raw mut (*this).state0_, &raw mut (*this).state1_))
    }

    /// Returns the next pseudorandom, uniformly distributed int64 value from this
    /// random number generator's sequence. The general contract of |NextInt64()|
    /// is that one 64-bit int value is pseudorandomly generated and returned.
    /// All 2^64 possible integer values are produced with (approximately) equal
    /// probability.
    pub unsafe fn NextInt64(this: *mut Self) -> isize {
        base_bit_cast_T_144_2b5b3::<usize, isize>(&Self::XorShift128(
            &raw mut (*this).state0_,
            &raw mut (*this).state1_,
        ))
    }

    /// Fills the elements of a specified array of bytes with random numbers.
    pub unsafe fn NextBytes(this: *mut Self, buffer: *mut rt::c_void, buflen: usize) {
        for n in 0..buflen {
            *(buffer as *mut u8).add(n) = Self::Next(this, 8) as u8;
        }
    }
}

pub unsafe fn ComplementSample(ret: *mut vector_ElementOfImplCorpusType, set: *const unordered_set_usize, max: usize) {
    *ret = vector_ElementOfImplCorpusType::new();
    let _result = rt::guard(ret);
    vector_ElementOfImplCorpusType::__Cr_reserve_usize_1bad0(
        ret,
        max.wrapping_sub(unordered_set_usize::__Cr_size_const_25261(set)),
    );
    let mut i: usize = 0;
    while i < max {
        if unordered_set_usize::count_usize_ref(set, &raw const i) == 0 {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(ret, i);
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

impl RandomNumberGenerator {
    /// Returns the next pseudorandom set of n unique uint64 values smaller than
    /// max.
    /// n must be less or equal to max.
    pub unsafe fn NextSample(ret: *mut vector_ElementOfImplCorpusType, this: *mut Self, max: usize, n: usize) {
        let _cmp = CmpLEImpl_usize_usize(n, max);
        rt::check!(_cmp, V8_Fatal, c"n <= max");
        if n == 0 {
            *ret = vector_ElementOfImplCorpusType::new();
            return;
        }
        // Choose to select or exclude, whatever needs fewer generator calls.
        let smaller_part = max.wrapping_sub(n).min(n);
        let mut selected = unordered_set_usize::new();
        let _selected = rt::guard(&raw mut selected);
        let mut counter: usize = 0;
        while unordered_set_usize::__Cr_size_const_25261(&raw const selected) != smaller_part
            && counter / 3 < smaller_part
        {
            let x: usize = rt::f64_to_usize(Self::NextDouble(this) * max as f64);
            let _cmp = CmpLTImpl_usize_usize(x, max);
            rt::check!(_cmp, V8_Fatal, c"x < max");
            unordered_set_usize::__Cr_insert_usize_ref_a9a43(&raw mut selected, &raw const x);
            counter = counter.wrapping_add(1);
        }
        if unordered_set_usize::__Cr_size_const_25261(&raw const selected) == smaller_part {
            if smaller_part != n {
                ComplementSample(ret, &raw const selected, max);
                return;
            }
            vector_ElementOfImplCorpusType::__Cr_ctor_T_T_211_eed57(
                ret,
                unordered_set_usize::__Cr_begin_aca29(&raw mut selected),
                unordered_set_usize::__Cr_end_58833(&raw mut selected),
            );
            return;
        }
        // Failed to select numbers in smaller_part * 3 steps, try different approach.
        Self::NextSampleSlow(ret, this, max, n, &raw const selected);
    }

    /// Returns the next pseudorandom set of n unique uint64 values smaller than
    /// max.
    /// n must be less or equal to max.
    /// max - |excluded| must be less or equal to n.
    ///
    /// Generates list of all possible values and removes random values from it
    /// until size reaches n.
    pub unsafe fn NextSampleSlow(
        ret: *mut vector_ElementOfImplCorpusType,
        this: *mut Self,
        max: usize,
        n: usize,
        excluded: *const unordered_set_usize,
    ) {
        let _cmp = CmpGEImpl_usize_usize(max.wrapping_sub(unordered_set_usize::__Cr_size_const_25261(excluded)), n);
        rt::check!(_cmp, V8_Fatal, c"max - excluded.size() >= n");
        let mut result = vector_ElementOfImplCorpusType::new();
        let _result = rt::guard(&raw mut result);
        vector_ElementOfImplCorpusType::__Cr_reserve_usize_1bad0(
            &raw mut result,
            max.wrapping_sub(unordered_set_usize::__Cr_size_const_25261(excluded)),
        );
        let mut i: usize = 0;
        while i < max {
            if unordered_set_usize::count_usize_ref(excluded, &raw const i) == 0 {
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(&raw mut result, i);
            }
            i = i.wrapping_add(1);
        }
        // Decrease result vector until it contains values to select or exclude,
        // whatever needs fewer generator calls.
        let larger_part = max.wrapping_sub(n).max(n);
        // Excluded set may cause that initial result is already smaller than
        // larget_part.
        while vector_ElementOfImplCorpusType::size(&raw const result) != larger_part
            && vector_ElementOfImplCorpusType::size(&raw const result) > n
        {
            let x: usize = rt::f64_to_usize(
                Self::NextDouble(this) * vector_ElementOfImplCorpusType::size(&raw const result) as f64,
            );
            let _cmp = CmpLTImpl_usize_usize(x, vector_ElementOfImplCorpusType::size(&raw const result));
            rt::check!(_cmp, V8_Fatal, c"x < result.size()");
            __Cr_swap_T_T_41_4e003::<usize>(
                vector_ElementOfImplCorpusType::op_index(&raw mut result, x),
                vector_ElementOfImplCorpusType::back(&raw mut result),
            );
            vector_ElementOfImplCorpusType::__Cr_pop_back_a6347(&raw mut result);
        }
        if vector_ElementOfImplCorpusType::size(&raw const result) != n {
            {
                rt::temp!(t_1, unordered_set_usize);
                unordered_set_usize::ctor___wrap_iter_usize_ptr(
                    t_1.p(),
                    vector_ElementOfImplCorpusType::begin(&raw mut result),
                    vector_ElementOfImplCorpusType::end(&raw mut result),
                );
                ComplementSample(ret, t_1.live(), max);
            }
            return;
        }
        *ret = vector_ElementOfImplCorpusType::__Cr_new_T_8c437(&raw mut result);
    }

    pub unsafe fn Next(this: *mut Self, bits: i32) -> i32 {
        let random = Self::XorShift128(&raw mut (*this).state0_, &raw mut (*this).state1_);
        random.wrapping_shr(64i32.wrapping_sub(bits) as u32) as i32
    }

    /// Override the current ssed.
    pub unsafe fn SetSeed(this: *mut Self, seed: isize) {
        (*this).initial_seed_ = seed;
        (*this).state0_ = Self::MurmurHash3(base_bit_cast_T_144_2b5b3::<isize, usize>(&raw const seed));
        (*this).state1_ = Self::MurmurHash3(!(*this).state0_);
        rt::check!((*this).state0_ != 0 || (*this).state1_ != 0, V8_Fatal, c"state0_ != 0 || state1_ != 0");
    }

    // LINT.ThenChange(/src/builtins/math.tq:xorshift128)

    pub unsafe fn MurmurHash3(mut h: usize) -> usize {
        h ^= h >> 33;
        h = h.wrapping_mul(0xFF51AFD7ED558CCD);
        h ^= h >> 33;
        h = h.wrapping_mul(0xC4CEB9FE1A85EC53);
        h ^= h >> 33;
        h
    }
}

// -----------------------------------------------------------------------------
// RandomNumberGenerator

// This class is used to generate a stream of pseudo-random numbers. The class
// uses a 64-bit seed, which is passed through MurmurHash3 to create two 64-bit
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
// using v8::V8::SetEntropySource(), which provides reasonable entropy, see:
// https://code.google.com/p/v8/issues/detail?id=2905
// This class is neither reentrant nor threadsafe.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomNumberGenerator {
    pub initial_seed_: isize,
    pub state0_: usize,
    pub state1_: usize,
}

impl RandomNumberGenerator {
    #[inline]
    pub unsafe fn ctor_isize(this: *mut Self, seed: isize) { Self::SetSeed(this, seed); }

    /// Returns the next pseudorandom, uniformly distributed int value from this
    /// random number generator's sequence. The general contract of |NextInt()| is
    /// that one int value is pseudorandomly generated and returned.
    /// All 2^32 possible integer values are produced with (approximately) equal
    /// probability.
    #[inline(always)]
    pub unsafe fn NextInt(this: *mut Self) -> i32 { Self::Next(this, 32) }

    /// Returns the next pseudorandom, uniformly distributed boolean value from
    /// this random number generator's sequence. The general contract of
    /// |NextBoolean()| is that one boolean value is pseudorandomly generated and
    /// returned. The values true and false are produced with (approximately) equal
    /// probability.
    #[inline(always)]
    pub unsafe fn NextBool(this: *mut Self) -> bool { Self::Next(this, 1) != 0 }

    #[inline]
    pub unsafe fn initial_seed(this: *const Self) -> isize { (*this).initial_seed_ }

    /// LINT.IfChange(xorshift128)
    /// Static and exposed for external use.
    #[inline]
    pub unsafe fn ToDouble(random: usize) -> f64 {
        // Get a random [0,2**53) integer value (up to MAX_SAFE_INTEGER) by dropping
        // 11 bits of the state.
        let random_0_to_2_53 = (random >> 11) as f64;
        // Map this to [0,1) by division with 2**53.
        let k2_53: f64 = 9007199254740992.0;
        random_0_to_2_53 / k2_53
    }

    /// Static and exposed for external use.
    /// Generate random numbers using xorshift128+.
    #[inline]
    pub unsafe fn XorShift128(state0: *mut usize, state1: *mut usize) -> usize {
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
    pub unsafe fn call(this: *mut Self) -> u32 { Self::NextInt(this) as u32 }

    #[inline]
    pub unsafe fn min() -> u32 { 0 }
}
