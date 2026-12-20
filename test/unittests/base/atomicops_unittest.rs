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

use crate::lib::memory::{
    UniquePtrAtomicopsAtomicExchangeTest, UniquePtrAtomicopsAtomicIncrementBoundsTest,
    UniquePtrAtomicopsAtomicIncrementTest, UniquePtrAtomicopsCompareAndSwapTest, UniquePtrAtomicopsLoadTest,
    UniquePtrAtomicopsRelaxedMemcmpTest, UniquePtrAtomicopsRelaxedMemmoveTest, UniquePtrAtomicopsStoreTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::atomicops::{
    acquire_load_i32, acquire_load_isize, relaxed_atomic_increment_i32, relaxed_atomic_increment_isize,
    relaxed_compare_and_swap_i32, relaxed_compare_and_swap_isize, relaxed_load_i32, relaxed_load_i8,
    relaxed_load_isize, relaxed_memcmp, relaxed_memmove, relaxed_store_i32, relaxed_store_i8, relaxed_store_isize,
    release_store_i32, release_store_isize,
};
use crate::src::base::logging::{check_eq, check_gt, check_lt, cmp_eq_impl_i8_u8, v8_fatal};
use crate::test_::unittests::copies::src::base::atomicops::{relaxed_atomic_exchange_i32, relaxed_atomic_exchange_isize};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

macro_rules! check_equ {
    ($v1:expr, $v2:expr, $text:literal) => {
        let _cmp = crate::src::copies::base::logging::cmp_eq_impl_isize_isize($v1, $v2);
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
    rt::memset_inline(&raw mut prev_word_value as *mut rt::c_void, 0xFFi32, size_of::<i32>());
    rt::memset_inline(&raw mut next_word_value as *mut rt::c_void, 0xEEi32, size_of::<i32>());
    s.prev_word = prev_word_value;
    s.count = 0;
    s.next_word = next_word_value;
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, 1) as isize,
        1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 1)) == static_cast<int64_t>(1)"
    );
    check_equ!(s.count as isize, 1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, 2) as isize,
        3,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 2)) == static_cast<int64_t>(3)"
    );
    check_equ!(s.count as isize, 3, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, 3) as isize,
        6,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 3)) == static_cast<int64_t>(6)"
    );
    check_equ!(s.count as isize, 6, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(6)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, -3) as isize,
        3,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -3)) == static_cast<int64_t>(3)"
    );
    check_equ!(s.count as isize, 3, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, -2) as isize,
        1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -2)) == static_cast<int64_t>(1)"
    );
    check_equ!(s.count as isize, 1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, -1) as isize,
        0,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(0)"
    );
    check_equ!(s.count as isize, 0, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, -1) as isize,
        -1,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(-1)"
    );
    check_equ!(s.count as isize, -1, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-1)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, -4) as isize,
        -5,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -4)) == static_cast<int64_t>(-5)"
    );
    check_equ!(s.count as isize, -5, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-5)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
        c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)"
    );
    check_equ!(
        relaxed_atomic_increment_i32(&raw mut s.count, 5) as isize,
        0,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 5)) == static_cast<int64_t>(0)"
    );
    check_equ!(s.count as isize, 0, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    check_equ!(
        s.prev_word as isize,
        prev_word_value as isize,
        c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)"
    );
    check_equ!(
        s.next_word as isize,
        next_word_value as isize,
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
    rt::memset_inline(&raw mut prev_word_value as *mut rt::c_void, 0xFFi32, size_of::<isize>());
    rt::memset_inline(&raw mut next_word_value as *mut rt::c_void, 0xEEi32, size_of::<isize>());
    s.prev_word = prev_word_value;
    s.count = 0;
    s.next_word = next_word_value;
    check_equ!(
        relaxed_atomic_increment_isize(&raw mut s.count, 1),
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
        relaxed_atomic_increment_isize(&raw mut s.count, 2),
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
        relaxed_atomic_increment_isize(&raw mut s.count, 3),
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
        relaxed_atomic_increment_isize(&raw mut s.count, -3),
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
        relaxed_atomic_increment_isize(&raw mut s.count, -2),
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
        relaxed_atomic_increment_isize(&raw mut s.count, -1),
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
        relaxed_atomic_increment_isize(&raw mut s.count, -1),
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
        relaxed_atomic_increment_isize(&raw mut s.count, -4),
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
        relaxed_atomic_increment_isize(&raw mut s.count, 5),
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
    let mut prev = relaxed_compare_and_swap_i32(&raw mut value, 0, 1);
    check_equ!(1, value as isize, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, prev as isize, c"static_cast<int64_t>(0) == static_cast<int64_t>(prev)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: i32 = (1 << (size_of::<i32>() * 8 - 2)) + 11;
    value = k_test_val;
    prev = relaxed_compare_and_swap_i32(&raw mut value, 0, 5);
    check_equ!(k_test_val as isize, value as isize, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val as isize, prev as isize, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
    value = k_test_val;
    prev = relaxed_compare_and_swap_i32(&raw mut value, k_test_val, 5);
    check_equ!(5, value as isize, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val as isize, prev as isize, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
}

pub unsafe fn test_compare_and_swap_isize() {
    let mut value: isize = 0;
    let mut prev = relaxed_compare_and_swap_isize(&raw mut value, 0, 1);
    check_equ!(1, value, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, prev, c"static_cast<int64_t>(0) == static_cast<int64_t>(prev)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: isize = (1 << (size_of::<isize>() * 8 - 2)) + 11;
    value = k_test_val;
    prev = relaxed_compare_and_swap_isize(&raw mut value, 0, 5);
    check_equ!(k_test_val, value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, prev, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
    value = k_test_val;
    prev = relaxed_compare_and_swap_isize(&raw mut value, k_test_val, 5);
    check_equ!(5, value, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, prev, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
}

pub unsafe fn test_atomic_exchange_i32() {
    let mut value: i32 = 0;
    let mut new_value = relaxed_atomic_exchange_i32(&raw mut value, 1);
    check_equ!(1, value as isize, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, new_value as isize, c"static_cast<int64_t>(0) == static_cast<int64_t>(new_value)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: i32 = (1 << (size_of::<i32>() * 8 - 2)) + 11;
    value = k_test_val;
    new_value = relaxed_atomic_exchange_i32(&raw mut value, k_test_val);
    check_equ!(k_test_val as isize, value as isize, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(
        k_test_val as isize,
        new_value as isize,
        c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)"
    );
    value = k_test_val;
    new_value = relaxed_atomic_exchange_i32(&raw mut value, 5);
    check_equ!(5, value as isize, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(
        k_test_val as isize,
        new_value as isize,
        c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)"
    );
}

pub unsafe fn test_atomic_exchange_isize() {
    let mut value: isize = 0;
    let mut new_value = relaxed_atomic_exchange_isize(&raw mut value, 1);
    check_equ!(1, value, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    check_equ!(0, new_value, c"static_cast<int64_t>(0) == static_cast<int64_t>(new_value)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: isize = (1 << (size_of::<isize>() * 8 - 2)) + 11;
    value = k_test_val;
    new_value = relaxed_atomic_exchange_isize(&raw mut value, k_test_val);
    check_equ!(k_test_val, value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, new_value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
    value = k_test_val;
    new_value = relaxed_atomic_exchange_isize(&raw mut value, 5);
    check_equ!(5, value, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    check_equ!(k_test_val, new_value, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
}

pub unsafe fn test_atomic_increment_bounds_i32() {
    // Test at 32-bit boundary for 64-bit atomic type.
    let test_val: i32 = 1 << (size_of::<i32>() * 8 / 2);
    let mut value = test_val - 1;
    let new_value = relaxed_atomic_increment_i32(&raw mut value, 1);
    check_equ!(test_val as isize, value as isize, c"static_cast<int64_t>(test_val) == static_cast<int64_t>(value)");
    check_equ!(value as isize, new_value as isize, c"static_cast<int64_t>(value) == static_cast<int64_t>(new_value)");
    relaxed_atomic_increment_i32(&raw mut value, -1);
    check_equ!(
        (test_val - 1) as isize,
        value as isize,
        c"static_cast<int64_t>(test_val - 1) == static_cast<int64_t>(value)"
    );
}

pub unsafe fn test_atomic_increment_bounds_isize() {
    // Test at 32-bit boundary for 64-bit atomic type.
    let test_val: isize = 1 << (size_of::<isize>() * 8 / 2);
    let mut value = test_val - 1;
    let new_value = relaxed_atomic_increment_isize(&raw mut value, 1);
    check_equ!(test_val, value, c"static_cast<int64_t>(test_val) == static_cast<int64_t>(value)");
    check_equ!(value, new_value, c"static_cast<int64_t>(value) == static_cast<int64_t>(new_value)");
    relaxed_atomic_increment_isize(&raw mut value, -1);
    check_equ!(test_val - 1, value, c"static_cast<int64_t>(test_val - 1) == static_cast<int64_t>(value)");
}

/// Return an AtomicType with the value 0xA5A5A5..
pub unsafe fn test_fill_value_i8() -> i8 {
    let mut val: i8 = 0;
    rt::memset_inline(&raw mut val as *mut rt::c_void, 0xA5i32, size_of::<i8>());
    val
}

pub unsafe fn test_fill_value_i32() -> i32 {
    let mut val: i32 = 0;
    rt::memset_inline(&raw mut val as *mut rt::c_void, 0xA5i32, size_of::<i32>());
    val
}

pub unsafe fn test_fill_value_isize() -> isize {
    let mut val: isize = 0;
    rt::memset_inline(&raw mut val as *mut rt::c_void, 0xA5i32, size_of::<isize>());
    val
}

/// This is a simple sanity check to ensure that values are correct.
/// Not testing atomicity.
pub unsafe fn test_store_i32() {
    let val1 = test_fill_value_i32();
    let val2: i32 = -1;
    let mut value: i32 = 0;
    relaxed_store_i32(&raw mut value, val1);
    check_equ!(val1 as isize, value as isize, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    relaxed_store_i32(&raw mut value, val2);
    check_equ!(val2 as isize, value as isize, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
    release_store_i32(&raw mut value, val1);
    check_equ!(val1 as isize, value as isize, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    release_store_i32(&raw mut value, val2);
    check_equ!(val2 as isize, value as isize, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

pub unsafe fn test_store_isize() {
    let val1 = test_fill_value_isize();
    let val2: isize = -1;
    let mut value: isize = 0;
    relaxed_store_isize(&raw mut value, val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    relaxed_store_isize(&raw mut value, val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
    release_store_isize(&raw mut value, val1);
    check_equ!(val1, value, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    release_store_isize(&raw mut value, val2);
    check_equ!(val2, value, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

/// Merge this test with test_store as soon as we have Atomic8 acquire
/// and release stores.
pub unsafe fn test_store_atomic8() {
    let val1 = test_fill_value_i8();
    let val2: i8 = -1;
    let mut value: i8 = 0;
    relaxed_store_i8(&raw mut value, val1);
    check_equ!(val1 as isize, value as isize, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    relaxed_store_i8(&raw mut value, val2);
    check_equ!(val2 as isize, value as isize, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

/// This is a simple sanity check to ensure that values are correct.
/// Not testing atomicity.
pub unsafe fn test_load_i32() {
    let val1 = test_fill_value_i32();
    let val2: i32 = -1;
    let mut value = val1;
    check_equ!(
        val1 as isize,
        relaxed_load_i32(&raw const value) as isize,
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2 as isize,
        relaxed_load_i32(&raw const value) as isize,
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val1;
    check_equ!(
        val1 as isize,
        acquire_load_i32(&raw const value) as isize,
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Acquire_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2 as isize,
        acquire_load_i32(&raw const value) as isize,
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Acquire_Load(&value))"
    );
}

pub unsafe fn test_load_isize() {
    let val1 = test_fill_value_isize();
    let val2: isize = -1;
    let mut value = val1;
    check_equ!(
        val1,
        relaxed_load_isize(&raw const value),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        relaxed_load_isize(&raw const value),
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val1;
    check_equ!(
        val1,
        acquire_load_isize(&raw const value),
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Acquire_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2,
        acquire_load_isize(&raw const value),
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
        val1 as isize,
        relaxed_load_i8(&raw const value) as isize,
        c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
    value = val2;
    check_equ!(
        val2 as isize,
        relaxed_load_i8(&raw const value) as isize,
        c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicIncrementTest {
    pub base: Test,
}

impl AtomicopsAtomicIncrementTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_atomic_increment_i32();
        test_atomic_increment_isize();
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsAtomicIncrementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtomicIncrement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                242,
            ),
            UniquePtrAtomicopsAtomicIncrementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsAtomicIncrementTest>>(
                    TestFactoryImplVtable::<AtomicopsAtomicIncrementTest>::new_atomicops_atomic_increment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsAtomicIncrementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_ATOMIC_INCREMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsAtomicIncrementTestVtable {
            destroy: AtomicopsAtomicIncrementTest::destroy,
            delete: |p0| unsafe {
                AtomicopsAtomicIncrementTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsAtomicIncrementTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsCompareAndSwapTest {
    pub base: Test,
}

impl AtomicopsCompareAndSwapTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_compare_and_swap_i32();
        test_compare_and_swap_isize();
    }
}

pub static ATOMICOPS_COMPARE_AND_SWAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_compare_and_swap_test_test_info() {
    *ATOMICOPS_COMPARE_AND_SWAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsCompareAndSwapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareAndSwap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    247,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                247,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                247,
            ),
            UniquePtrAtomicopsCompareAndSwapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsCompareAndSwapTest>>(
                    TestFactoryImplVtable::<AtomicopsCompareAndSwapTest>::new_atomicops_compare_and_swap_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsCompareAndSwapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_COMPARE_AND_SWAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsCompareAndSwapTestVtable {
            destroy: AtomicopsCompareAndSwapTest::destroy,
            delete: |p0| unsafe {
                AtomicopsCompareAndSwapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsCompareAndSwapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicExchangeTest {
    pub base: Test,
}

impl AtomicopsAtomicExchangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_atomic_exchange_i32();
        test_atomic_exchange_isize();
    }
}

pub static ATOMICOPS_ATOMIC_EXCHANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_atomic_exchange_test_test_info() {
    *ATOMICOPS_ATOMIC_EXCHANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsAtomicExchangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrAtomicopsAtomicExchangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsAtomicExchangeTest>>(
                    TestFactoryImplVtable::<AtomicopsAtomicExchangeTest>::new_atomicops_atomic_exchange_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsAtomicExchangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_ATOMIC_EXCHANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsAtomicExchangeTestVtable {
            destroy: AtomicopsAtomicExchangeTest::destroy,
            delete: |p0| unsafe {
                AtomicopsAtomicExchangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsAtomicExchangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsAtomicIncrementBoundsTest {
    pub base: Test,
}

impl AtomicopsAtomicIncrementBoundsTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_atomic_increment_bounds_i32();
        test_atomic_increment_bounds_isize();
    }
}

pub static ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_atomic_increment_bounds_test_test_info() {
    *ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsAtomicIncrementBoundsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AtomicIncrementBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    257,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                257,
            ),
            UniquePtrAtomicopsAtomicIncrementBoundsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsAtomicIncrementBoundsTest>>(TestFactoryImplVtable::<AtomicopsAtomicIncrementBoundsTest>::new_atomicops_atomic_increment_bounds_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsAtomicIncrementBoundsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_ATOMIC_INCREMENT_BOUNDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AtomicopsAtomicIncrementBoundsTestVtable {
        destroy: AtomicopsAtomicIncrementBoundsTest::destroy,
        delete: |p0| unsafe {
            AtomicopsAtomicIncrementBoundsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicopsAtomicIncrementBoundsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsStoreTest {
    pub base: Test,
}

impl AtomicopsStoreTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_store_atomic8();
        test_store_i32();
        test_store_isize();
    }
}

pub static ATOMICOPS_STORE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_store_test_test_info() {
    *ATOMICOPS_STORE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsStoreTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrAtomicopsStoreTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsStoreTest>>(TestFactoryImplVtable::<
                    AtomicopsStoreTest,
                >::new_atomicops_store_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsStoreTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_STORE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsStoreTestVtable {
            destroy: AtomicopsStoreTest::destroy,
            delete: |p0| unsafe {
                AtomicopsStoreTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsStoreTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsLoadTest {
    pub base: Test,
}

impl AtomicopsLoadTest {
    pub unsafe fn test_body(this: *mut Self) {
        test_load_atomic8();
        test_load_i32();
        test_load_isize();
    }
}

pub static ATOMICOPS_LOAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_load_test_test_info() {
    *ATOMICOPS_LOAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsLoadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    268,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                268,
            ),
            UniquePtrAtomicopsLoadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsLoadTest>>(TestFactoryImplVtable::<
                    AtomicopsLoadTest,
                >::new_atomicops_load_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsLoadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_LOAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsLoadTestVtable {
            destroy: AtomicopsLoadTest::destroy,
            delete: |p0| unsafe {
                AtomicopsLoadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsLoadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsRelaxedMemmoveTest {
    pub base: Test,
}

impl AtomicopsRelaxedMemmoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let len: usize = 6;
        rt::local!(arr, [i8; 6]);
        {
            for i in 0..len {
                *(arr as *mut i8).add(i) = i as i8;
            }
            relaxed_memmove((arr as *mut i8).add(2), (arr as *mut i8).add(3), 2);
            let mut expected: [u8; 6] = [0, 1, 3, 4, 4, 5];
            for i in 0..len {
                let _cmp = cmp_eq_impl_i8_u8(*(arr as *mut i8).add(i), *(&raw mut expected as *mut u8).add(i));
                rt::check!(_cmp, v8_fatal, c"arr[i] == expected[i]");
            }
        }
        for i in 0..len {
            *(arr as *mut i8).add(i) = i as i8;
        }
        relaxed_memmove((arr as *mut i8).add(3), (arr as *mut i8).add(2), 2);
        let mut expected: [u8; 6] = [0, 1, 2, 2, 3, 5];
        for i in 0..len {
            let _cmp = cmp_eq_impl_i8_u8(*(arr as *mut i8).add(i), *(&raw mut expected as *mut u8).add(i));
            rt::check!(_cmp, v8_fatal, c"arr[i] == expected[i]");
        }
    }
}

pub static ATOMICOPS_RELAXED_MEMMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_relaxed_memmove_test_test_info() {
    *ATOMICOPS_RELAXED_MEMMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicopsRelaxedMemmoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Relaxed_Memmove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrAtomicopsRelaxedMemmoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsRelaxedMemmoveTest>>(
                    TestFactoryImplVtable::<AtomicopsRelaxedMemmoveTest>::new_atomicops_relaxed_memmove_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicopsRelaxedMemmoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_RELAXED_MEMMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsRelaxedMemmoveTestVtable {
            destroy: AtomicopsRelaxedMemmoveTest::destroy,
            delete: |p0| unsafe {
                AtomicopsRelaxedMemmoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsRelaxedMemmoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicopsRelaxedMemcmpTest {
    pub base: Test,
}

impl AtomicopsRelaxedMemcmpTest {
    pub unsafe fn test_body(this: *mut Self) {
        let len: usize = 50;
        rt::local!(arr1, [i8; 50]);
        rt::local!(arr1_same, [i8; 50]);
        rt::local!(arr2, [i8; 50]);
        for i in 0..len {
            let p = (arr1_same as *mut i8).add(i);
            *p = i as i8;
            *(arr1 as *mut i8).add(i) = *p;
            *(arr2 as *mut i8).add(i) = (i + 1) as i8;
        }
        for offset in 0..len {
            let arr1p = (arr1 as *mut i8).add(offset) as *const i8;
            let arr1_samep = (arr1_same as *mut i8).add(offset) as *const i8;
            let arr2p = (arr2 as *mut i8).add(offset) as *const i8;
            let len_2 = len - offset;
            check_eq!(0, relaxed_memcmp(arr1p, arr1p, len_2), c"0 == Relaxed_Memcmp(arr1p, arr1p, len)");
            check_eq!(0, relaxed_memcmp(arr1p, arr1_samep, len_2), c"0 == Relaxed_Memcmp(arr1p, arr1_samep, len)");
            check_lt!(relaxed_memcmp(arr1p, arr2p, len_2), 0, c"Relaxed_Memcmp(arr1p, arr2p, len) < 0");
            check_gt!(relaxed_memcmp(arr2p, arr1p, len_2), 0, c"Relaxed_Memcmp(arr2p, arr1p, len) > 0");
        }
    }
}

pub static ATOMICOPS_RELAXED_MEMCMP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomicops_relaxed_memcmp_test_test_info() {
    *ATOMICOPS_RELAXED_MEMCMP_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrAtomicopsRelaxedMemcmpTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Relaxed_Memcmp".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        291,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                    291,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                    291,
                ),
                UniquePtrAtomicopsRelaxedMemcmpTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicopsRelaxedMemcmpTest>>(
                        TestFactoryImplVtable::<AtomicopsRelaxedMemcmpTest>::new_atomicops_relaxed_memcmp_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AtomicopsRelaxedMemcmpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ATOMICOPS_RELAXED_MEMCMP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: AtomicopsRelaxedMemcmpTestVtable {
            destroy: AtomicopsRelaxedMemcmpTest::destroy,
            delete: |p0| unsafe {
                AtomicopsRelaxedMemcmpTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicopsRelaxedMemcmpTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
