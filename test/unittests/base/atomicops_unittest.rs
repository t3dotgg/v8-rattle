// Copyright 2014 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From test/unittests/base/atomicops-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrAtomicopsAtomicExchangeTest, UniquePtrAtomicopsAtomicIncrementBoundsTest,
    UniquePtrAtomicopsAtomicIncrementTest, UniquePtrAtomicopsCompareAndSwapTest, UniquePtrAtomicopsLoadTest,
    UniquePtrAtomicopsRelaxedMemcmpTest, UniquePtrAtomicopsRelaxedMemmoveTest, UniquePtrAtomicopsStoreTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::atomicops::{
    acquire_load_i32, acquire_load_isize, relaxed_atomic_exchange, relaxed_atomic_increment_i32,
    relaxed_atomic_increment_isize, relaxed_compare_and_swap_i32, relaxed_compare_and_swap_isize, relaxed_load_i32,
    relaxed_load_i8, relaxed_load_isize, relaxed_memcmp, relaxed_memmove, relaxed_store_i32, relaxed_store_i8,
    relaxed_store_isize, release_store_i32, release_store_isize,
};
use crate::src::base::logging::{check_eq, check_gt, check_lt, cmp_eq_impl_i8_u8, v8_fatal};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

macro_rules! check_equ {
    ($v1:expr, $v2:expr, $text:literal) => {
        let _cmp = $v1 == $v2;
        rt::check!(_cmp, crate::src::base::logging::v8_fatal, $text);
    };
}
pub(crate) use check_equ;

pub unsafe fn test_atomic_increment_i32() {
    // For now, we just test the single-threaded execution.

    // Use a guard value to make sure that relaxed_atomic_increment doesn't
    // go outside the expected address bounds.  This is to test that the
    // 32-bit relaxed_atomic_increment doesn't do the wrong thing on 64-bit
    // machines.
    let mut s = rt::room!(TestAtomicIncrementStruct<i32>);
    let mut prev_word_value: i32 = 0;
    let mut next_word_value: i32 = 0;
    rt::memset_inline(prev_word_value.p().cast::<rt::c_void>(), 0xFFi32, size_of::<i32>());
    rt::memset_inline(next_word_value.p().cast::<rt::c_void>(), 0xEEi32, size_of::<i32>());
    s.prev_word = prev_word_value;
    s.count = 0;
    s.next_word = next_word_value;
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), 1),
        1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 1)) == static_cast<int64_t>(1)"
    );
    check_equ!(s.count, 1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), 2),
        3,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 2)) == static_cast<int64_t>(3)"
    );
    check_equ!(s.count, 3, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), 3),
        6,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 3)) == static_cast<int64_t>(6)"
    );
    check_equ!(s.count, 6, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(6)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), -3),
        3,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -3)) == static_cast<int64_t>(3)"
    );
    check_equ!(s.count, 3, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), -2),
        1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -2)) == static_cast<int64_t>(1)"
    );
    check_equ!(s.count, 1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), -1),
        0,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(0)"
    );
    check_equ!(s.count, 0, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), -1),
        -1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(-1)"
    );
    check_equ!(s.count, -1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-1)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), -4),
        -5,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -4)) == static_cast<int64_t>(-5)"
    );
    check_equ!(s.count, -5, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-5)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(s.count.p(), 5),
        0,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 5)) == static_cast<int64_t>(0)"
    );
    check_equ!(s.count, 0, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
}

pub unsafe fn test_atomic_increment_isize() {
    // For now, we just test the single-threaded execution.

    // Use a guard value to make sure that relaxed_atomic_increment doesn't
    // go outside the expected address bounds.  This is to test that the
    // 32-bit relaxed_atomic_increment doesn't do the wrong thing on 64-bit
    // machines.
    let mut s = rt::room!(TestAtomicIncrementStruct<isize>);
    let mut prev_word_value: isize = 0;
    let mut next_word_value: isize = 0;
    rt::memset_inline(prev_word_value.p().cast::<rt::c_void>(), 0xFFi32, size_of::<isize>());
    rt::memset_inline(next_word_value.p().cast::<rt::c_void>(), 0xEEi32, size_of::<isize>());
    s.prev_word = prev_word_value;
    s.count = 0;
    s.next_word = next_word_value;
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), 1),
        1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 1)) == static_cast<int64_t>(1)"
    );
    check_equ!(s.count, 1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), 2),
        3,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 2)) == static_cast<int64_t>(3)"
    );
    check_equ!(s.count, 3, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), 3),
        6,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 3)) == static_cast<int64_t>(6)"
    );
    check_equ!(s.count, 6, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(6)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), -3),
        3,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -3)) == static_cast<int64_t>(3)"
    );
    check_equ!(s.count, 3, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), -2),
        1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -2)) == static_cast<int64_t>(1)"
    );
    check_equ!(s.count, 1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), -1),
        0,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(0)"
    );
    check_equ!(s.count, 0, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), -1),
        -1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(-1)"
    );
    check_equ!(s.count, -1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-1)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), -4),
        -5,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -4)) == static_cast<int64_t>(-5)"
    );
    check_equ!(s.count, -5, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-5)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_isize(s.count.p(), 5),
        0,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 5)) == static_cast<int64_t>(0)"
    );
    check_equ!(s.count, 0, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    check_equ!(
        s.prev_word,
        prev_word_value,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word,
        next_word_value,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
}

// For now, we just test the single-threaded execution.

/// Use a guard value to make sure that relaxed_atomic_increment doesn't
/// go outside the expected address bounds.  This is to test that the
/// 32-bit relaxed_atomic_increment doesn't do the wrong thing on 64-bit
/// machines.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAtomicIncrementStruct<AtomicType> {
    pub prev_word: AtomicType,
    pub count: AtomicType,
    pub next_word: AtomicType,
}

pub unsafe fn test_compare_and_swap_i32() {
    let mut value: i32 = 0;
    let mut prev = relaxed_compare_and_swap_i32(value.p().raw(), 0, 1);
    check_equ!(1, value, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, prev, c"static_cast<int64_t>(0) == static_cast<int64_t>(prev)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: i32 = (1 << (size_of::<i32>() * 8 - 2)) + 11;
    value = k_test_val;
    prev = relaxed_compare_and_swap_i32(value.p().raw(), 0, 5);
    check_equ!(k_test_val, value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, prev, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
    value = k_test_val;
    prev = relaxed_compare_and_swap_i32(value.p().raw(), k_test_val, 5);
    check_equ!(5, value, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, prev, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
}

pub unsafe fn test_compare_and_swap_isize() {
    let mut value: isize = 0;
    let mut prev = relaxed_compare_and_swap_isize(value.p().raw(), 0, 1);
    check_equ!(1, value, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, prev, c"static_cast<int64_t>(0) == static_cast<int64_t>(prev)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: isize = (1 << (size_of::<isize>() * 8 - 2)) + 11;
    value = k_test_val;
    prev = relaxed_compare_and_swap_isize(value.p().raw(), 0, 5);
    check_equ!(k_test_val, value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, prev, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
    value = k_test_val;
    prev = relaxed_compare_and_swap_isize(value.p().raw(), k_test_val, 5);
    check_equ!(5, value, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, prev, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
}

pub unsafe fn test_atomic_exchange_i32() {
    let mut value: i32 = 0;
    let mut new_value = relaxed_atomic_exchange(value.p(), 1);
    check_equ!(1, value, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, new_value, c"static_cast<int64_t>(0) == static_cast<int64_t>(new_value)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: i32 = (1 << (size_of::<i32>() * 8 - 2)) + 11;
    value = k_test_val;
    new_value = relaxed_atomic_exchange(value.p(), k_test_val);
    check_equ!(k_test_val, value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, new_value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
    value = k_test_val;
    new_value = relaxed_atomic_exchange(value.p(), 5);
    check_equ!(5, value, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, new_value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
}

pub unsafe fn test_atomic_exchange_isize() {
    let mut value: isize = 0;
    let mut new_value = relaxed_atomic_exchange(value.p(), 1);
    check_equ!(1, value, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, new_value, c"static_cast<int64_t>(0) == static_cast<int64_t>(new_value)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: isize = (1 << (size_of::<isize>() * 8 - 2)) + 11;
    value = k_test_val;
    new_value = relaxed_atomic_exchange(value.p(), k_test_val);
    check_equ!(k_test_val, value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, new_value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
    value = k_test_val;
    new_value = relaxed_atomic_exchange(value.p(), 5);
    check_equ!(5, value, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, new_value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
}

pub unsafe fn test_atomic_increment_bounds_i32() {
    // Test at 32-bit boundary for 64-bit atomic type.
    let test_val: i32 = 1 << (size_of::<i32>() * 8 / 2);
    let mut value = test_val.wrapping_sub(1);
    let new_value = relaxed_atomic_increment_i32(value.p(), 1);
    check_equ!(test_val, value, c"static_cast<int64_t>(test_val) == static_cast<int64_t>(value)");
    check_equ!(value, new_value, c"static_cast<int64_t>(value) == static_cast<int64_t>(new_value)");
    relaxed_atomic_increment_i32(value.p(), -1);
    check_equ!(test_val.wrapping_sub(1), value, c"static_cast<int64_t>(test_val - 1) == static_cast<int64_t>(value)");
}

pub unsafe fn test_atomic_increment_bounds_isize() {
    // Test at 32-bit boundary for 64-bit atomic type.
    let test_val: isize = 1 << (size_of::<isize>() * 8 / 2);
    let mut value = test_val.wrapping_sub(1);
    let new_value = relaxed_atomic_increment_isize(value.p(), 1);
    check_equ!(test_val, value, c"static_cast<int64_t>(test_val) == static_cast<int64_t>(value)");
    check_equ!(value, new_value, c"static_cast<int64_t>(value) == static_cast<int64_t>(new_value)");
    relaxed_atomic_increment_isize(value.p(), -1);
    check_equ!(test_val.wrapping_sub(1), value, c"static_cast<int64_t>(test_val - 1) == static_cast<int64_t>(value)");
}

/// Return an AtomicType with the value 0xA5A5A5..
pub unsafe fn test_fill_value_i8() -> i8 {
    let mut val: i8 = 0;
    rt::memset_inline(val.p().cast::<rt::c_void>(), 0xA5i32, size_of::<i8>());
    val
}

pub unsafe fn test_fill_value_i32() -> i32 {
    let mut val: i32 = 0;
    rt::memset_inline(val.p().cast::<rt::c_void>(), 0xA5i32, size_of::<i32>());
    val
}

pub unsafe fn test_fill_value_isize() -> isize {
    let mut val: isize = 0;
    rt::memset_inline(val.p().cast::<rt::c_void>(), 0xA5i32, size_of::<isize>());
    val
}

/// This is a simple sanity check to ensure that values are correct.
/// Not testing atomicity.
pub unsafe fn test_store_i32() {
    let val1 = test_fill_value_i32();
    let val2: i32 = -1;
    let mut value: i32 = 0;
    relaxed_store_i32(value.p().raw(), val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    relaxed_store_i32(value.p().raw(), val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
    release_store_i32(value.p().raw(), val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    release_store_i32(value.p().raw(), val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

pub unsafe fn test_store_isize() {
    let val1 = test_fill_value_isize();
    let val2: isize = -1;
    let mut value: isize = 0;
    relaxed_store_isize(value.p().raw(), val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    relaxed_store_isize(value.p().raw(), val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
    release_store_isize(value.p().raw(), val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    release_store_isize(value.p().raw(), val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

/// Merge this test with test_store as soon as we have Atomic8 acquire
/// and release stores.
pub unsafe fn test_store_atomic8() {
    let val1 = test_fill_value_i8();
    let val2: i8 = -1;
    let mut value: i8 = 0;
    relaxed_store_i8(value.p().raw(), val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    relaxed_store_i8(value.p().raw(), val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

/// This is a simple sanity check to ensure that values are correct.
/// Not testing atomicity.
pub unsafe fn test_load_i32() {
    let val1 = test_fill_value_i32();
    let val2: i32 = -1;
    let mut value = val1;
    check_equ!(
        val1,
        relaxed_load_i32(value.p().raw()),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        relaxed_load_i32(value.p().raw()),
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val1;
    check_equ!(
        val1,
        acquire_load_i32(value.p().raw()),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Acquire_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        acquire_load_i32(value.p().raw()),
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Acquire_Load(&value))"
    );
}

pub unsafe fn test_load_isize() {
    let val1 = test_fill_value_isize();
    let val2: isize = -1;
    let mut value = val1;
    check_equ!(
        val1,
        relaxed_load_isize(value.p().raw()),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        relaxed_load_isize(value.p().raw()),
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val1;
    check_equ!(
        val1,
        acquire_load_isize(value.p().raw()),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Acquire_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        acquire_load_isize(value.p().raw()),
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Acquire_Load(&value))"
    );
}

/// Merge this test with test_load as soon as we have Atomic8 acquire
/// and release loads.
pub unsafe fn test_load_atomic8() {
    let val1 = test_fill_value_i8();
    let val2: i8 = -1;
    let mut value = val1;
    check_equ!(
        val1,
        relaxed_load_i8(value.p().raw()),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        relaxed_load_i8(value.p().raw()),
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicIncrementTest {
    pub base: Test,
}

rt::derives!(AtomicopsAtomicIncrementTest, base: Test);

impl AtomicopsAtomicIncrementTest {
    pub unsafe fn test_body(&self) {
        test_atomic_increment_i32();
        test_atomic_increment_isize();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"AtomicIncrement".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    242,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                242,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                242,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsAtomicIncrementTest>(
                    TestFactoryImpl::<AtomicopsAtomicIncrementTest>::new_atomicops_atomic_increment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsAtomicIncrementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_ATOMIC_INCREMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicIncrementTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsAtomicIncrementTest),
    pub delete: unsafe fn(*mut AtomicopsAtomicIncrementTest),
    pub set_up: unsafe fn(*mut AtomicopsAtomicIncrementTest),
    pub tear_down: unsafe fn(*mut AtomicopsAtomicIncrementTest),
    pub test_body: unsafe fn(*mut AtomicopsAtomicIncrementTest),
    pub setup: unsafe fn(*mut AtomicopsAtomicIncrementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_ATOMIC_INCREMENT_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsAtomicIncrementTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsAtomicIncrementTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsCompareAndSwapTest {
    pub base: Test,
}

rt::derives!(AtomicopsCompareAndSwapTest, base: Test);

impl AtomicopsCompareAndSwapTest {
    pub unsafe fn test_body(&self) {
        test_compare_and_swap_i32();
        test_compare_and_swap_isize();
    }
}

pub static ATOMICOPS_COMPARE_AND_SWAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_compare_and_swap_test_test_info() {
    *ATOMICOPS_COMPARE_AND_SWAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"CompareAndSwap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    247,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                247,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                247,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsCompareAndSwapTest>(
                    TestFactoryImpl::<AtomicopsCompareAndSwapTest>::new_atomicops_compare_and_swap_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsCompareAndSwapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_COMPARE_AND_SWAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsCompareAndSwapTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsCompareAndSwapTest),
    pub delete: unsafe fn(*mut AtomicopsCompareAndSwapTest),
    pub set_up: unsafe fn(*mut AtomicopsCompareAndSwapTest),
    pub tear_down: unsafe fn(*mut AtomicopsCompareAndSwapTest),
    pub test_body: unsafe fn(*mut AtomicopsCompareAndSwapTest),
    pub setup: unsafe fn(*mut AtomicopsCompareAndSwapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_COMPARE_AND_SWAP_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsCompareAndSwapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsCompareAndSwapTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicExchangeTest {
    pub base: Test,
}

rt::derives!(AtomicopsAtomicExchangeTest, base: Test);

impl AtomicopsAtomicExchangeTest {
    pub unsafe fn test_body(&self) {
        test_atomic_exchange_i32();
        test_atomic_exchange_isize();
    }
}

pub static ATOMICOPS_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_atomic_exchange_test_test_info() {
    *ATOMICOPS_ATOMIC_EXCHANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"AtomicExchange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    252,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                252,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                252,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsAtomicExchangeTest>(
                    TestFactoryImpl::<AtomicopsAtomicExchangeTest>::new_atomicops_atomic_exchange_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsAtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_ATOMIC_EXCHANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicExchangeTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsAtomicExchangeTest),
    pub delete: unsafe fn(*mut AtomicopsAtomicExchangeTest),
    pub set_up: unsafe fn(*mut AtomicopsAtomicExchangeTest),
    pub tear_down: unsafe fn(*mut AtomicopsAtomicExchangeTest),
    pub test_body: unsafe fn(*mut AtomicopsAtomicExchangeTest),
    pub setup: unsafe fn(*mut AtomicopsAtomicExchangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_ATOMIC_EXCHANGE_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsAtomicExchangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsAtomicExchangeTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicIncrementBoundsTest {
    pub base: Test,
}

rt::derives!(AtomicopsAtomicIncrementBoundsTest, base: Test);

impl AtomicopsAtomicIncrementBoundsTest {
    pub unsafe fn test_body(&self) {
        test_atomic_increment_bounds_i32();
        test_atomic_increment_bounds_isize();
    }
}

pub static ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_atomic_increment_bounds_test_test_info() {
    *ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"AtomicIncrementBounds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    257,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                257,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                257,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsAtomicIncrementBoundsTest>(
                    TestFactoryImpl::<AtomicopsAtomicIncrementBoundsTest>::new_atomicops_atomic_increment_bounds_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsAtomicIncrementBoundsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicIncrementBoundsTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsAtomicIncrementBoundsTest),
    pub delete: unsafe fn(*mut AtomicopsAtomicIncrementBoundsTest),
    pub set_up: unsafe fn(*mut AtomicopsAtomicIncrementBoundsTest),
    pub tear_down: unsafe fn(*mut AtomicopsAtomicIncrementBoundsTest),
    pub test_body: unsafe fn(*mut AtomicopsAtomicIncrementBoundsTest),
    pub setup: unsafe fn(*mut AtomicopsAtomicIncrementBoundsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicopsAtomicIncrementBoundsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AtomicopsAtomicIncrementBoundsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsStoreTest {
    pub base: Test,
}

rt::derives!(AtomicopsStoreTest, base: Test);

impl AtomicopsStoreTest {
    pub unsafe fn test_body(&self) {
        test_store_atomic8();
        test_store_i32();
        test_store_isize();
    }
}

pub static ATOMICOPS_STORE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_store_test_test_info() {
    *ATOMICOPS_STORE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"Store".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    262,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                262,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                262,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsStoreTest>(
                    TestFactoryImpl::<AtomicopsStoreTest>::new_atomicops_store_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsStoreTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_STORE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsStoreTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsStoreTest),
    pub delete: unsafe fn(*mut AtomicopsStoreTest),
    pub set_up: unsafe fn(*mut AtomicopsStoreTest),
    pub tear_down: unsafe fn(*mut AtomicopsStoreTest),
    pub test_body: unsafe fn(*mut AtomicopsStoreTest),
    pub setup: unsafe fn(*mut AtomicopsStoreTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_STORE_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsStoreTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsStoreTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsLoadTest {
    pub base: Test,
}

rt::derives!(AtomicopsLoadTest, base: Test);

impl AtomicopsLoadTest {
    pub unsafe fn test_body(&self) {
        test_load_atomic8();
        test_load_i32();
        test_load_isize();
    }
}

pub static ATOMICOPS_LOAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_load_test_test_info() {
    *ATOMICOPS_LOAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"Load".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    268,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                268,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                268,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsLoadTest>(
                    TestFactoryImpl::<AtomicopsLoadTest>::new_atomicops_load_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsLoadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_LOAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsLoadTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsLoadTest),
    pub delete: unsafe fn(*mut AtomicopsLoadTest),
    pub set_up: unsafe fn(*mut AtomicopsLoadTest),
    pub tear_down: unsafe fn(*mut AtomicopsLoadTest),
    pub test_body: unsafe fn(*mut AtomicopsLoadTest),
    pub setup: unsafe fn(*mut AtomicopsLoadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_LOAD_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsLoadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsLoadTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsRelaxedMemmoveTest {
    pub base: Test,
}

rt::derives!(AtomicopsRelaxedMemmoveTest, base: Test);

impl AtomicopsRelaxedMemmoveTest {
    pub unsafe fn test_body(&self) {
        let len: usize = 6;
        rt::local!(arr, [i8; 6]);
        {
            for i in 0..len {
                *arr.cast::<i8>().add(i).m() = i as i8;
            }
            relaxed_memmove(arr.cast::<i8>().add(2), arr.cast::<i8>().add(3), 2);
            let mut expected: [u8; 6] = [0, 1, 3, 4, 4, 5];
            for i in 0..len {
                let _cmp = cmp_eq_impl_i8_u8(*arr.cast::<i8>().add(i), *expected.p().cast::<u8>().add(i));
                rt::check!(_cmp, v8_fatal, c"arr[i] == expected[i]");
            }
        }
        for i in 0..len {
            *arr.cast::<i8>().add(i).m() = i as i8;
        }
        relaxed_memmove(arr.cast::<i8>().add(3), arr.cast::<i8>().add(2), 2);
        let mut expected: [u8; 6] = [0, 1, 2, 2, 3, 5];
        for i in 0..len {
            let _cmp = cmp_eq_impl_i8_u8(*arr.cast::<i8>().add(i), *expected.p().cast::<u8>().add(i));
            rt::check!(_cmp, v8_fatal, c"arr[i] == expected[i]");
        }
    }
}

pub static ATOMICOPS_RELAXED_MEMMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_relaxed_memmove_test_test_info() {
    *ATOMICOPS_RELAXED_MEMMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"Relaxed_Memmove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    274,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                274,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                274,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsRelaxedMemmoveTest>(
                    TestFactoryImpl::<AtomicopsRelaxedMemmoveTest>::new_atomicops_relaxed_memmove_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsRelaxedMemmoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_RELAXED_MEMMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsRelaxedMemmoveTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsRelaxedMemmoveTest),
    pub delete: unsafe fn(*mut AtomicopsRelaxedMemmoveTest),
    pub set_up: unsafe fn(*mut AtomicopsRelaxedMemmoveTest),
    pub tear_down: unsafe fn(*mut AtomicopsRelaxedMemmoveTest),
    pub test_body: unsafe fn(*mut AtomicopsRelaxedMemmoveTest),
    pub setup: unsafe fn(*mut AtomicopsRelaxedMemmoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_RELAXED_MEMMOVE_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsRelaxedMemmoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsRelaxedMemmoveTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsRelaxedMemcmpTest {
    pub base: Test,
}

rt::derives!(AtomicopsRelaxedMemcmpTest, base: Test);

impl AtomicopsRelaxedMemcmpTest {
    pub unsafe fn test_body(&self) {
        let len: usize = 50;
        rt::local!(arr1, [i8; 50]);
        rt::local!(arr1_same, [i8; 50]);
        rt::local!(arr2, [i8; 50]);
        for i in 0..len {
            let p = arr1_same.cast::<i8>().add(i);
            *p.m() = i as i8;
            *arr1.cast::<i8>().add(i).m() = *p;
            *arr2.cast::<i8>().add(i).m() = (i + 1) as i8;
        }
        for offset in 0..len {
            let arr1p = arr1.cast::<i8>().add(offset);
            let arr1_samep = arr1_same.cast::<i8>().add(offset);
            let arr2p = arr2.cast::<i8>().add(offset);
            let len_2 = len - offset;
            check_eq!(0, relaxed_memcmp(arr1p, arr1p, len_2), c"0 == Relaxed_Memcmp(arr1p, arr1p, len)");
            check_eq!(0, relaxed_memcmp(arr1p, arr1_samep, len_2), c"0 == Relaxed_Memcmp(arr1p, arr1_samep, len)");
            check_lt!(relaxed_memcmp(arr1p, arr2p, len_2), 0, c"Relaxed_Memcmp(arr1p, arr2p, len) < 0");
            check_gt!(relaxed_memcmp(arr2p, arr1p, len_2), 0, c"Relaxed_Memcmp(arr2p, arr1p, len) > 0");
        }
    }
}

pub static ATOMICOPS_RELAXED_MEMCMP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomicops_relaxed_memcmp_test_test_info() {
    *ATOMICOPS_RELAXED_MEMCMP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"Atomicops".p(), rt::zeroed!(allocator<i8>))).0),
            c"Relaxed_Memcmp".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/atomicops-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    291,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                291,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".p(),
                291,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicopsRelaxedMemcmpTest>(
                    TestFactoryImpl::<AtomicopsRelaxedMemcmpTest>::new_atomicops_relaxed_memcmp_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicopsRelaxedMemcmpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMICOPS_RELAXED_MEMCMP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsRelaxedMemcmpTestVtable {
    pub destroy: unsafe fn(*mut AtomicopsRelaxedMemcmpTest),
    pub delete: unsafe fn(*mut AtomicopsRelaxedMemcmpTest),
    pub set_up: unsafe fn(*mut AtomicopsRelaxedMemcmpTest),
    pub tear_down: unsafe fn(*mut AtomicopsRelaxedMemcmpTest),
    pub test_body: unsafe fn(*mut AtomicopsRelaxedMemcmpTest),
    pub setup: unsafe fn(*mut AtomicopsRelaxedMemcmpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMICOPS_RELAXED_MEMCMP_TEST_VTABLE: rt::Const<(rt::VTable<AtomicopsRelaxedMemcmpTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AtomicopsRelaxedMemcmpTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
