// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/utils/random-number-generator.cc, src/base/utils/random-number-generator.h

use crate::imports::getrandom;
use crate::lib::memory::allocator;
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::stdio2::fread;
use crate::src::base::bits::is_power_of_two_i32;
use crate::src::base::lazy_instance::LazyMutex;
use crate::src::base::logging::{check, check_ge, check_le, check_lt};
use crate::src::base::macros::bit_cast;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::base::platform::time::{Time, TimeTicks};
use crate::src::base::platform::wrappers::{fclose, fopen};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct_with_seed(&self, seed: isize) { self.set_seed(seed); }

    /// Returns the next pseudorandom, uniformly distributed int value from this
    /// random number generator's sequence. The general contract of |next_int()| is
    /// that one int value is pseudorandomly generated and returned.
    /// All 2^32 possible integer values are produced with (approximately) equal
    /// probability.
    #[inline(always)]
    pub unsafe fn next_int(&self) -> i32 { self.next(32) }

    /// Returns the next pseudorandom, uniformly distributed boolean value from
    /// this random number generator's sequence. The general contract of
    /// |NextBoolean()| is that one boolean value is pseudorandomly generated and
    /// returned. The values true and false are produced with (approximately) equal
    /// probability.
    #[inline(always)]
    pub unsafe fn next_bool(&self) -> bool { self.next(1) != 0 }

    #[inline]
    pub unsafe fn initial_seed(&self) -> isize { self.initial_seed }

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
    pub unsafe fn xor_shift128(state0: Ptr<usize>, state1: Ptr<usize>) -> usize {
        let mut s1 = *state0;
        let s0 = *state1;
        *state0.m() = s0;
        s1 ^= s1 << 23;
        s1 ^= s1 >> 17;
        s1 ^= s0;
        s1 ^= s0 >> 26;
        *state1.m() = s1;
        s0.wrapping_add(s1)
    }

    #[inline]
    pub unsafe fn call(&self) -> u32 { self.next_int() as u32 }

    #[inline]
    pub unsafe fn min() -> u32 { 0 }
}

pub static ENTROPY_MUTEX: rt::Global<LazyMutex> = rt::Global::zeroed();

#[cfg(not(feature = "libv8.so"))]
pub static ENTROPY_SOURCE: rt::Global<Option<unsafe fn(*mut u8, usize) -> bool>> = rt::Global::new(None);

impl RandomNumberGenerator {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn set_entropy_source(source: Option<unsafe fn(*mut u8, usize) -> bool>) {
        let _lock_guard = rt::scoped(MutexGuard::new(ENTROPY_MUTEX.p().pointer::<8>()));
        *ENTROPY_SOURCE.p().m() = source;
    }

    pub unsafe fn construct(&self) {
        // Check if embedder supplied an entropy source.
        {
            let _lock_guard = rt::scoped(MutexGuard::new(ENTROPY_MUTEX.p().pointer::<8>()));
            if (*ENTROPY_SOURCE.p()).is_some() {
                let mut seed: isize = 0;
                if rt::known(*ENTROPY_SOURCE.p())(seed.p().raw() as *mut u8, size_of::<isize>()) {
                    self.set_seed(seed);
                    return;
                }
            }
        }
        // The kernel's generator, without the file: opening, buffering and closing
        // that takes six calls and reads 4 KB.
        let mut random_seed: isize = 0;
        if getrandom(random_seed.p().raw() as *mut rt::c_void, size_of::<isize>(), 1) as usize == size_of::<isize>() {
            self.set_seed(random_seed);
            return;
        }
        // Gather entropy from /dev/urandom if available.
        let fp = fopen(c"/dev/urandom".p(), c"rb".p());
        if !fp.is_null() {
            let mut seed: isize = 0;
            let n = fread(seed.p().raw() as *mut rt::c_void, size_of::<isize>(), 1, fp.raw());
            fclose(fp);
            if n == 1 {
                self.set_seed(seed);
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
        let mut seed = Time::now_from_system_time().to_internal_value() << 24;
        seed ^= TimeTicks::now().to_internal_value();
        self.set_seed(seed);
    }

    /// Returns a pseudorandom, uniformly distributed int value between 0
    /// (inclusive) and the specified max value (exclusive), drawn from this random
    /// number generator's sequence. The general contract of |next_int(int)| is that
    /// one int value in the specified range is pseudorandomly generated and
    /// returned. All max possible int values are produced with (approximately)
    /// equal probability.
    pub unsafe fn next_int_with_max(&self, max: i32) -> i32 {
        rt::dcheck!(0 < max);
        // Fast path if max is a power of 2.
        if is_power_of_two_i32(max) {
            return ((max as isize * self.next(31) as isize) >> 31) as i32;
        }
        loop {
            let rnd = self.next(31);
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
    pub unsafe fn next_double(&self) -> f64 { Self::to_double(Self::xor_shift128(self.state0.p(), self.state1.p())) }

    /// Returns the next pseudorandom, uniformly distributed int64 value from this
    /// random number generator's sequence. The general contract of |next_int64()|
    /// is that one 64-bit int value is pseudorandomly generated and returned.
    /// All 2^64 possible integer values are produced with (approximately) equal
    /// probability.
    pub unsafe fn next_int64(&self) -> isize {
        bit_cast(Ptr::to(&mut Self::xor_shift128(self.state0.p(), self.state1.p())))
    }

    /// Fills the elements of a specified array of bytes with random numbers.
    pub unsafe fn next_bytes(&self, buffer: Ptr<rt::c_void>, buflen: usize) {
        for n in 0..buflen {
            *buffer.cast::<u8>().add(n).m() = self.next(8) as u8;
        }
    }
}

pub unsafe fn complement_sample(ret: Ptr<vector<usize, allocator<usize>>>, set: Ptr<UnorderedSetUsize>, max: usize) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    ret.reserve_usize(max.wrapping_sub(set.size()));
    let mut i: usize = 0;
    while i < max {
        if set.count(i.p()) == 0 {
            ret.push_back_copy_usize_2(i);
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

impl RandomNumberGenerator {
    /// Returns the next pseudorandom set of n unique uint64 values smaller than
    /// max.
    /// n must be less or equal to max.
    pub unsafe fn next_sample(&self, ret: Ptr<vector<usize, allocator<usize>>>, max: usize, n: usize) {
        check_le!(n, max, c"n <= max");
        if n == 0 {
            *ret.m() = vector::new();
            return;
        }
        // Choose to select or exclude, whatever needs fewer generator calls.
        let smaller_part = max.wrapping_sub(n).min(n);
        rt::scoped!(UnorderedSetUsize, selected = UnorderedSetUsize::new());
        let mut counter: usize = 0;
        while selected.size() != smaller_part && counter / 3 < smaller_part {
            let x: usize = rt::f64_to_usize(self.next_double() * max as f64);
            check_lt!(x, max, c"x < max");
            selected.insert_copy(x.p());
            counter = counter.wrapping_add(1);
        }
        if selected.size() == smaller_part {
            if smaller_part != n {
                complement_sample(ret, selected.p(), max);
                return;
            }
            *ret.m() = vector::with_first_first_2(selected.begin_mut(), selected.end_mut());
            return;
        }
        // Failed to select numbers in smaller_part * 3 steps, try different approach.
        self.next_sample_slow(ret, max, n, selected.p());
    }

    /// Returns the next pseudorandom set of n unique uint64 values smaller than
    /// max.
    /// n must be less or equal to max.
    /// max - |excluded| must be less or equal to n.
    ///
    /// Generates list of all possible values and removes random values from it
    /// until size reaches n.
    pub unsafe fn next_sample_slow(
        &self,
        ret: Ptr<vector<usize, allocator<usize>>>,
        max: usize,
        n: usize,
        excluded: Ptr<UnorderedSetUsize>,
    ) {
        check_ge!(max.wrapping_sub(excluded.size()), n, c"max - excluded.size() >= n");
        rt::scoped!(vector<usize, allocator<usize>>, result = vector::<usize, allocator<usize>>::new());
        result.reserve_usize(max.wrapping_sub(excluded.size()));
        let mut i: usize = 0;
        while i < max {
            if excluded.count(i.p()) == 0 {
                result.push_back_copy_usize_2(i);
            }
            i = i.wrapping_add(1);
        }
        // Decrease result vector until it contains values to select or exclude,
        // whatever needs fewer generator calls.
        let larger_part = max.wrapping_sub(n).max(n);
        // Excluded set may cause that initial result is already smaller than
        // larget_part.
        while result.size() != larger_part && result.size() > n {
            let x: usize = rt::f64_to_usize(self.next_double() * result.size() as f64);
            check_lt!(x, result.size(), c"x < result.size()");
            swap_mut(result.index_mut(x), result.back_mut());
            result.pop_back();
        }
        if result.size() != n {
            {
                rt::object!(t = UnorderedSetUsize::construct_with_first(result.begin_mut(), result.end_mut()));
                complement_sample(ret, t, max);
            }
            return;
        }
        *ret.m() = vector::new_move(result.p());
    }

    pub unsafe fn next(&self, bits: i32) -> i32 {
        rt::dcheck!(0 < bits);
        rt::dcheck!(32 >= bits);
        let random = Self::xor_shift128(self.state0.p(), self.state1.p());
        random.wrapping_shr(64i32.wrapping_sub(bits) as u32) as i32
    }

    /// Override the current ssed.
    pub unsafe fn set_seed(&self, seed: isize) {
        self.m().initial_seed = seed;
        self.m().state0 = Self::murmur_hash3(bit_cast::<usize, _>(seed.p()));
        self.m().state1 = Self::murmur_hash3(!self.state0);
        check!(self.state0 != 0 || self.state1 != 0, c"state0_ != 0 || state1_ != 0");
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

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/base/utils/random_number_generator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
