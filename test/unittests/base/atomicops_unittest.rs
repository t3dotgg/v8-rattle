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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_a29e_da29e, make_unique_T_712, unique_ptr_183b, unique_ptr_1b48, unique_ptr_5f60, unique_ptr_6fdf,
    unique_ptr_ee7e, unique_ptr_f0b6, unique_ptr_ff24,
};
use crate::lib::string::basic_string;
use crate::src::base::atomicops::{
    Acquire_Load_i32, Acquire_Load_isize, Relaxed_AtomicIncrement_i32, Relaxed_AtomicIncrement_isize,
    Relaxed_CompareAndSwap_i32, Relaxed_CompareAndSwap_isize, Relaxed_Load_i32, Relaxed_Load_i8, Relaxed_Load_isize,
    Relaxed_Memcmp, Relaxed_Memmove, Relaxed_Store_i32, Relaxed_Store_i8, Relaxed_Store_isize, Release_Store_i32,
    Release_Store_isize,
};
use crate::src::base::logging::{
    CmpEQImpl_i8_u8_443, CmpGTImpl_i32_i32, CmpLTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::test_::unittests::copies::src::base::atomicops::{Relaxed_AtomicExchange_i32, Relaxed_AtomicExchange_isize};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

pub unsafe fn TestAtomicIncrement_i32() {
    // For now, we just test the single-threaded execution.

    // Use a guard value to make sure that Relaxed_AtomicIncrement doesn't
    // go outside the expected address bounds.  This is to test that the
    // 32-bit Relaxed_AtomicIncrement doesn't do the wrong thing on 64-bit
    // machines.
    let mut s = rt::room!(TestAtomicIncrement_Struct<i32>);
    let mut prev_word_value: i32 = 0;
    let mut next_word_value: i32 = 0;
    rt::memset_inline(&raw mut prev_word_value as *mut rt::c_void, 0xFFi32, size_of::<i32>());
    rt::memset_inline(&raw mut next_word_value as *mut rt::c_void, 0xEEi32, size_of::<i32>());
    s.prev_word = prev_word_value;
    s.count = 0;
    s.next_word = next_word_value;
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, 1) as isize, 1);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 1)) == static_cast<int64_t>(1)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 1);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, 2) as isize, 3);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 2)) == static_cast<int64_t>(3)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 3);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, 3) as isize, 6);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 3)) == static_cast<int64_t>(6)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 6);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(6)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, -3) as isize, 3);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -3)) == static_cast<int64_t>(3)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 3);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, -2) as isize, 1);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -2)) == static_cast<int64_t>(1)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 1);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, -1) as isize, 0);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(0)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 0);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, -1) as isize, -1);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(-1)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, -1);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-1)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, -4) as isize, -5);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -4)) == static_cast<int64_t>(-5)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, -5);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-5)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_i32(&raw mut s.count, 5) as isize, 0);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 5)) == static_cast<int64_t>(0)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count as isize, 0);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word as isize, prev_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word as isize, next_word_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
}

pub unsafe fn TestAtomicIncrement_isize() {
    // For now, we just test the single-threaded execution.

    // Use a guard value to make sure that Relaxed_AtomicIncrement doesn't
    // go outside the expected address bounds.  This is to test that the
    // 32-bit Relaxed_AtomicIncrement doesn't do the wrong thing on 64-bit
    // machines.
    let mut s = rt::room!(TestAtomicIncrement_Struct<isize>);
    let mut prev_word_value: isize = 0;
    let mut next_word_value: isize = 0;
    rt::memset_inline(&raw mut prev_word_value as *mut rt::c_void, 0xFFi32, size_of::<isize>());
    rt::memset_inline(&raw mut next_word_value as *mut rt::c_void, 0xEEi32, size_of::<isize>());
    s.prev_word = prev_word_value;
    s.count = 0;
    s.next_word = next_word_value;
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, 1), 1);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 1)) == static_cast<int64_t>(1)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 1);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, 2), 3);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 2)) == static_cast<int64_t>(3)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 3);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, 3), 6);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 3)) == static_cast<int64_t>(6)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 6);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(6)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, -3), 3);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -3)) == static_cast<int64_t>(3)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 3);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(3)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, -2), 1);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -2)) == static_cast<int64_t>(1)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 1);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(1)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, -1), 0);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(0)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 0);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, -1), -1);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -1)) == static_cast<int64_t>(-1)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, -1);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-1)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, -4), -5);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, -4)) == static_cast<int64_t>(-5)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, -5);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(-5)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
    let _cmp = CmpEQImpl_isize_isize(Relaxed_AtomicIncrement_isize(&raw mut s.count, 5), 0);
    rt::check!(
        _cmp,
        V8_Fatal,
        c"static_cast<int64_t>(Relaxed_AtomicIncrement(&s.count, 5)) == static_cast<int64_t>(0)"
    );
    let _cmp = CmpEQImpl_isize_isize(s.count, 0);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.count) == static_cast<int64_t>(0)");
    let _cmp = CmpEQImpl_isize_isize(s.prev_word, prev_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.prev_word) == static_cast<int64_t>(prev_word_value)");
    let _cmp = CmpEQImpl_isize_isize(s.next_word, next_word_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(s.next_word) == static_cast<int64_t>(next_word_value)");
}

// For now, we just test the single-threaded execution.

/// Use a guard value to make sure that Relaxed_AtomicIncrement doesn't
/// go outside the expected address bounds.  This is to test that the
/// 32-bit Relaxed_AtomicIncrement doesn't do the wrong thing on 64-bit
/// machines.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestAtomicIncrement_Struct<AtomicType> {
    pub prev_word: AtomicType,
    pub count: AtomicType,
    pub next_word: AtomicType,
}

pub unsafe fn TestCompareAndSwap_i32() {
    let mut value: i32 = 0;
    let mut prev = Relaxed_CompareAndSwap_i32(&raw mut value, 0, 1);
    let _cmp = CmpEQImpl_isize_isize(1, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(0, prev as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(0) == static_cast<int64_t>(prev)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: i32 = (1 << (size_of::<i32>() * 8 - 2)) + 11;
    value = k_test_val;
    prev = Relaxed_CompareAndSwap_i32(&raw mut value, 0, 5);
    let _cmp = CmpEQImpl_isize_isize(k_test_val as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val as isize, prev as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
    value = k_test_val;
    prev = Relaxed_CompareAndSwap_i32(&raw mut value, k_test_val, 5);
    let _cmp = CmpEQImpl_isize_isize(5, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val as isize, prev as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
}

pub unsafe fn TestCompareAndSwap_isize() {
    let mut value: isize = 0;
    let mut prev = Relaxed_CompareAndSwap_isize(&raw mut value, 0, 1);
    let _cmp = CmpEQImpl_isize_isize(1, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(0, prev);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(0) == static_cast<int64_t>(prev)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: isize = (1 << (size_of::<isize>() * 8 - 2)) + 11;
    value = k_test_val;
    prev = Relaxed_CompareAndSwap_isize(&raw mut value, 0, 5);
    let _cmp = CmpEQImpl_isize_isize(k_test_val, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val, prev);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
    value = k_test_val;
    prev = Relaxed_CompareAndSwap_isize(&raw mut value, k_test_val, 5);
    let _cmp = CmpEQImpl_isize_isize(5, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val, prev);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(prev)");
}

pub unsafe fn TestAtomicExchange_i32() {
    let mut value: i32 = 0;
    let mut new_value = Relaxed_AtomicExchange_i32(&raw mut value, 1);
    let _cmp = CmpEQImpl_isize_isize(1, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(0, new_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(0) == static_cast<int64_t>(new_value)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: i32 = (1 << (size_of::<i32>() * 8 - 2)) + 11;
    value = k_test_val;
    new_value = Relaxed_AtomicExchange_i32(&raw mut value, k_test_val);
    let _cmp = CmpEQImpl_isize_isize(k_test_val as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val as isize, new_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
    value = k_test_val;
    new_value = Relaxed_AtomicExchange_i32(&raw mut value, 5);
    let _cmp = CmpEQImpl_isize_isize(5, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val as isize, new_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
}

pub unsafe fn TestAtomicExchange_isize() {
    let mut value: isize = 0;
    let mut new_value = Relaxed_AtomicExchange_isize(&raw mut value, 1);
    let _cmp = CmpEQImpl_isize_isize(1, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(1) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(0, new_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(0) == static_cast<int64_t>(new_value)");
    // Use a test value that has non-zero bits in both halves, for testing
    // the 64-bit implementation on 32-bit platforms.
    let k_test_val: isize = (1 << (size_of::<isize>() * 8 - 2)) + 11;
    value = k_test_val;
    new_value = Relaxed_AtomicExchange_isize(&raw mut value, k_test_val);
    let _cmp = CmpEQImpl_isize_isize(k_test_val, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val, new_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
    value = k_test_val;
    new_value = Relaxed_AtomicExchange_isize(&raw mut value, 5);
    let _cmp = CmpEQImpl_isize_isize(5, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(5) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(k_test_val, new_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(k_test_val) == static_cast<int64_t>(new_value)");
}

pub unsafe fn TestAtomicIncrementBounds_i32() {
    // Test at 32-bit boundary for 64-bit atomic type.
    let test_val: i32 = 1 << (size_of::<i32>() * 8 / 2);
    let mut value = test_val.wrapping_sub(1);
    let new_value = Relaxed_AtomicIncrement_i32(&raw mut value, 1);
    let _cmp = CmpEQImpl_isize_isize(test_val as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(test_val) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(value as isize, new_value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(value) == static_cast<int64_t>(new_value)");
    Relaxed_AtomicIncrement_i32(&raw mut value, -1);
    let _cmp = CmpEQImpl_isize_isize(test_val.wrapping_sub(1) as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(test_val - 1) == static_cast<int64_t>(value)");
}

pub unsafe fn TestAtomicIncrementBounds_isize() {
    // Test at 32-bit boundary for 64-bit atomic type.
    let test_val: isize = 1 << (size_of::<isize>() * 8 / 2);
    let mut value = test_val.wrapping_sub(1);
    let new_value = Relaxed_AtomicIncrement_isize(&raw mut value, 1);
    let _cmp = CmpEQImpl_isize_isize(test_val, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(test_val) == static_cast<int64_t>(value)");
    let _cmp = CmpEQImpl_isize_isize(value, new_value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(value) == static_cast<int64_t>(new_value)");
    Relaxed_AtomicIncrement_isize(&raw mut value, -1);
    let _cmp = CmpEQImpl_isize_isize(test_val.wrapping_sub(1), value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(test_val - 1) == static_cast<int64_t>(value)");
}

/// Return an AtomicType with the value 0xA5A5A5..
pub unsafe fn TestFillValue_i8() -> i8 {
    let mut val: i8 = 0;
    rt::memset_inline(&raw mut val as *mut rt::c_void, 0xA5i32, size_of::<i8>());
    val
}

pub unsafe fn TestFillValue_i32() -> i32 {
    let mut val: i32 = 0;
    rt::memset_inline(&raw mut val as *mut rt::c_void, 0xA5i32, size_of::<i32>());
    val
}

pub unsafe fn TestFillValue_isize() -> isize {
    let mut val: isize = 0;
    rt::memset_inline(&raw mut val as *mut rt::c_void, 0xA5i32, size_of::<isize>());
    val
}

/// This is a simple sanity check to ensure that values are correct.
/// Not testing atomicity.
pub unsafe fn TestStore_i32() {
    let kVal1 = TestFillValue_i32();
    let kVal2: i32 = -1;
    let mut value: i32 = 0;
    Relaxed_Store_i32(&raw mut value, kVal1);
    let _cmp = CmpEQImpl_isize_isize(kVal1 as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    Relaxed_Store_i32(&raw mut value, kVal2);
    let _cmp = CmpEQImpl_isize_isize(kVal2 as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
    Release_Store_i32(&raw mut value, kVal1);
    let _cmp = CmpEQImpl_isize_isize(kVal1 as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    Release_Store_i32(&raw mut value, kVal2);
    let _cmp = CmpEQImpl_isize_isize(kVal2 as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

pub unsafe fn TestStore_isize() {
    let kVal1 = TestFillValue_isize();
    let kVal2: isize = -1;
    let mut value: isize = 0;
    Relaxed_Store_isize(&raw mut value, kVal1);
    let _cmp = CmpEQImpl_isize_isize(kVal1, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    Relaxed_Store_isize(&raw mut value, kVal2);
    let _cmp = CmpEQImpl_isize_isize(kVal2, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
    Release_Store_isize(&raw mut value, kVal1);
    let _cmp = CmpEQImpl_isize_isize(kVal1, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    Release_Store_isize(&raw mut value, kVal2);
    let _cmp = CmpEQImpl_isize_isize(kVal2, value);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

/// Merge this test with TestStore as soon as we have Atomic8 acquire
/// and release stores.
pub unsafe fn TestStoreAtomic8() {
    let kVal1 = TestFillValue_i8();
    let kVal2: i8 = -1;
    let mut value: i8 = 0;
    Relaxed_Store_i8(&raw mut value, kVal1);
    let _cmp = CmpEQImpl_isize_isize(kVal1 as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(value)");
    Relaxed_Store_i8(&raw mut value, kVal2);
    let _cmp = CmpEQImpl_isize_isize(kVal2 as isize, value as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(value)");
}

/// This is a simple sanity check to ensure that values are correct.
/// Not testing atomicity.
pub unsafe fn TestLoad_i32() {
    let kVal1 = TestFillValue_i32();
    let kVal2: i32 = -1;
    let mut value = kVal1;
    let _cmp = CmpEQImpl_isize_isize(kVal1 as isize, Relaxed_Load_i32(&raw const value) as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))");
    value = kVal2;
    let _cmp = CmpEQImpl_isize_isize(kVal2 as isize, Relaxed_Load_i32(&raw const value) as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))");
    value = kVal1;
    let _cmp = CmpEQImpl_isize_isize(kVal1 as isize, Acquire_Load_i32(&raw const value) as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Acquire_Load(&value))");
    value = kVal2;
    let _cmp = CmpEQImpl_isize_isize(kVal2 as isize, Acquire_Load_i32(&raw const value) as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Acquire_Load(&value))");
}

pub unsafe fn TestLoad_isize() {
    let kVal1 = TestFillValue_isize();
    let kVal2: isize = -1;
    let mut value = kVal1;
    let _cmp = CmpEQImpl_isize_isize(kVal1, Relaxed_Load_isize(&raw const value));
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))");
    value = kVal2;
    let _cmp = CmpEQImpl_isize_isize(kVal2, Relaxed_Load_isize(&raw const value));
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))");
    value = kVal1;
    let _cmp = CmpEQImpl_isize_isize(kVal1, Acquire_Load_isize(&raw const value));
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Acquire_Load(&value))");
    value = kVal2;
    let _cmp = CmpEQImpl_isize_isize(kVal2, Acquire_Load_isize(&raw const value));
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Acquire_Load(&value))");
}

/// Merge this test with TestLoad as soon as we have Atomic8 acquire
/// and release loads.
pub unsafe fn TestLoadAtomic8() {
    let kVal1 = TestFillValue_i8();
    let kVal2: i8 = -1;
    let mut value = kVal1;
    let _cmp = CmpEQImpl_isize_isize(kVal1 as isize, Relaxed_Load_i8(&raw const value) as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal1) == static_cast<int64_t>(Relaxed_Load(&value))");
    value = kVal2;
    let _cmp = CmpEQImpl_isize_isize(kVal2 as isize, Relaxed_Load_i8(&raw const value) as isize);
    rt::check!(_cmp, V8_Fatal, c"static_cast<int64_t>(kVal2) == static_cast<int64_t>(Relaxed_Load(&value))");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_AtomicIncrement_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_AtomicIncrement_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_AtomicIncrement_Test),
    pub delete: unsafe fn(*mut Atomicops_AtomicIncrement_Test),
    pub SetUp: unsafe fn(*mut Atomicops_AtomicIncrement_Test),
    pub TearDown: unsafe fn(*mut Atomicops_AtomicIncrement_Test),
    pub TestBody: unsafe fn(*mut Atomicops_AtomicIncrement_Test),
    pub Setup: unsafe fn(*mut Atomicops_AtomicIncrement_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_AtomicIncrement_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_AtomicIncrement_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_AtomicIncrement_Test_vtable {
            destroy: Atomicops_AtomicIncrement_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_AtomicIncrement_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_AtomicIncrement_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_AtomicIncrement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_AtomicIncrement_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestAtomicIncrement_i32();
        TestAtomicIncrement_isize();
    }
}

pub static Atomicops_AtomicIncrement_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_AtomicIncrement_Test_test_info_() {
    *Atomicops_AtomicIncrement_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f60);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtomicIncrement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                242,
            ),
            unique_ptr_5f60::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_AtomicIncrement_Test>>(TestFactoryImpl::<
                    Atomicops_AtomicIncrement_Test,
                >::internal_new_001b5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_AtomicIncrement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_CompareAndSwap_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_CompareAndSwap_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_CompareAndSwap_Test),
    pub delete: unsafe fn(*mut Atomicops_CompareAndSwap_Test),
    pub SetUp: unsafe fn(*mut Atomicops_CompareAndSwap_Test),
    pub TearDown: unsafe fn(*mut Atomicops_CompareAndSwap_Test),
    pub TestBody: unsafe fn(*mut Atomicops_CompareAndSwap_Test),
    pub Setup: unsafe fn(*mut Atomicops_CompareAndSwap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_CompareAndSwap_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_CompareAndSwap_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_CompareAndSwap_Test_vtable {
            destroy: Atomicops_CompareAndSwap_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_CompareAndSwap_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_CompareAndSwap_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_CompareAndSwap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_CompareAndSwap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestCompareAndSwap_i32();
        TestCompareAndSwap_isize();
    }
}

pub static Atomicops_CompareAndSwap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_CompareAndSwap_Test_test_info_() {
    *Atomicops_CompareAndSwap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_183b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareAndSwap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                247,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                247,
            ),
            unique_ptr_183b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_CompareAndSwap_Test>>(TestFactoryImpl::<
                    Atomicops_CompareAndSwap_Test,
                >::internal_new_c13ca(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_CompareAndSwap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_AtomicExchange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_AtomicExchange_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_AtomicExchange_Test),
    pub delete: unsafe fn(*mut Atomicops_AtomicExchange_Test),
    pub SetUp: unsafe fn(*mut Atomicops_AtomicExchange_Test),
    pub TearDown: unsafe fn(*mut Atomicops_AtomicExchange_Test),
    pub TestBody: unsafe fn(*mut Atomicops_AtomicExchange_Test),
    pub Setup: unsafe fn(*mut Atomicops_AtomicExchange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_AtomicExchange_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_AtomicExchange_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_AtomicExchange_Test_vtable {
            destroy: Atomicops_AtomicExchange_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_AtomicExchange_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_AtomicExchange_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_AtomicExchange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_AtomicExchange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestAtomicExchange_i32();
        TestAtomicExchange_isize();
    }
}

pub static Atomicops_AtomicExchange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_AtomicExchange_Test_test_info_() {
    *Atomicops_AtomicExchange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a29e_da29e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtomicExchange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                252,
            ),
            __Cr_unique_ptr_a29e_da29e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_AtomicExchange_Test>>(TestFactoryImpl::<
                    Atomicops_AtomicExchange_Test,
                >::internal_new_3619a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_AtomicExchange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_AtomicIncrementBounds_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_AtomicIncrementBounds_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_AtomicIncrementBounds_Test),
    pub delete: unsafe fn(*mut Atomicops_AtomicIncrementBounds_Test),
    pub SetUp: unsafe fn(*mut Atomicops_AtomicIncrementBounds_Test),
    pub TearDown: unsafe fn(*mut Atomicops_AtomicIncrementBounds_Test),
    pub TestBody: unsafe fn(*mut Atomicops_AtomicIncrementBounds_Test),
    pub Setup: unsafe fn(*mut Atomicops_AtomicIncrementBounds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_AtomicIncrementBounds_Test_VTABLE: rt::Const<(
    rt::VTable<Atomicops_AtomicIncrementBounds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Atomicops_AtomicIncrementBounds_Test_vtable {
        destroy: Atomicops_AtomicIncrementBounds_Test::dtor,
        delete: |p0| unsafe {
            Atomicops_AtomicIncrementBounds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: Atomicops_AtomicIncrementBounds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl Atomicops_AtomicIncrementBounds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_AtomicIncrementBounds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestAtomicIncrementBounds_i32();
        TestAtomicIncrementBounds_isize();
    }
}

pub static Atomicops_AtomicIncrementBounds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_AtomicIncrementBounds_Test_test_info_() {
    *Atomicops_AtomicIncrementBounds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1b48);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AtomicIncrementBounds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                257,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                257,
            ),
            unique_ptr_1b48::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<Atomicops_AtomicIncrementBounds_Test>>(TestFactoryImpl::<
                        Atomicops_AtomicIncrementBounds_Test,
                    >::internal_new_81fe4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_AtomicIncrementBounds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Store_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Store_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_Store_Test),
    pub delete: unsafe fn(*mut Atomicops_Store_Test),
    pub SetUp: unsafe fn(*mut Atomicops_Store_Test),
    pub TearDown: unsafe fn(*mut Atomicops_Store_Test),
    pub TestBody: unsafe fn(*mut Atomicops_Store_Test),
    pub Setup: unsafe fn(*mut Atomicops_Store_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_Store_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_Store_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_Store_Test_vtable {
            destroy: Atomicops_Store_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_Store_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_Store_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_Store_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_Store_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestStoreAtomic8();
        TestStore_i32();
        TestStore_isize();
    }
}

pub static Atomicops_Store_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_Store_Test_test_info_() {
    *Atomicops_Store_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6fdf);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Store".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_6fdf::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_Store_Test>>(TestFactoryImpl::<
                    Atomicops_Store_Test,
                >::internal_new_924a6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_Store_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Load_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Load_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_Load_Test),
    pub delete: unsafe fn(*mut Atomicops_Load_Test),
    pub SetUp: unsafe fn(*mut Atomicops_Load_Test),
    pub TearDown: unsafe fn(*mut Atomicops_Load_Test),
    pub TestBody: unsafe fn(*mut Atomicops_Load_Test),
    pub Setup: unsafe fn(*mut Atomicops_Load_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_Load_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_Load_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_Load_Test_vtable {
            destroy: Atomicops_Load_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_Load_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_Load_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_Load_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_Load_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        TestLoadAtomic8();
        TestLoad_i32();
        TestLoad_isize();
    }
}

pub static Atomicops_Load_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_Load_Test_test_info_() {
    *Atomicops_Load_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee7e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Load".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                268,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                268,
            ),
            unique_ptr_ee7e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_Load_Test>>(TestFactoryImpl::<
                    Atomicops_Load_Test,
                >::internal_new_ff909(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_Load_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Relaxed_Memmove_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Relaxed_Memmove_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_Relaxed_Memmove_Test),
    pub delete: unsafe fn(*mut Atomicops_Relaxed_Memmove_Test),
    pub SetUp: unsafe fn(*mut Atomicops_Relaxed_Memmove_Test),
    pub TearDown: unsafe fn(*mut Atomicops_Relaxed_Memmove_Test),
    pub TestBody: unsafe fn(*mut Atomicops_Relaxed_Memmove_Test),
    pub Setup: unsafe fn(*mut Atomicops_Relaxed_Memmove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_Relaxed_Memmove_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_Relaxed_Memmove_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_Relaxed_Memmove_Test_vtable {
            destroy: Atomicops_Relaxed_Memmove_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_Relaxed_Memmove_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_Relaxed_Memmove_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_Relaxed_Memmove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_Relaxed_Memmove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kLen: usize = 6;
        rt::local!(arr, [i8; 6]);
        {
            for i in 0..kLen {
                *(arr as *mut i8).add(i) = i as i8;
            }
            Relaxed_Memmove((arr as *mut i8).add(2), (arr as *mut i8).add(3), 2);
            let mut expected: [u8; 6] = [0, 1, 3, 4, 4, 5];
            for i in 0..kLen {
                let _cmp = CmpEQImpl_i8_u8_443(*(arr as *mut i8).add(i), *(&raw mut expected as *mut u8).add(i));
                rt::check!(_cmp, V8_Fatal, c"arr[i] == expected[i]");
            }
        }
        for i in 0..kLen {
            *(arr as *mut i8).add(i) = i as i8;
        }
        Relaxed_Memmove((arr as *mut i8).add(3), (arr as *mut i8).add(2), 2);
        let mut expected: [u8; 6] = [0, 1, 2, 2, 3, 5];
        for i in 0..kLen {
            let _cmp = CmpEQImpl_i8_u8_443(*(arr as *mut i8).add(i), *(&raw mut expected as *mut u8).add(i));
            rt::check!(_cmp, V8_Fatal, c"arr[i] == expected[i]");
        }
    }
}

pub static Atomicops_Relaxed_Memmove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_Relaxed_Memmove_Test_test_info_() {
    *Atomicops_Relaxed_Memmove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff24);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Relaxed_Memmove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_ff24::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_Relaxed_Memmove_Test>>(TestFactoryImpl::<
                    Atomicops_Relaxed_Memmove_Test,
                >::internal_new_53091(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_Relaxed_Memmove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Relaxed_Memcmp_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Atomicops_Relaxed_Memcmp_Test_vtable {
    pub destroy: unsafe fn(*mut Atomicops_Relaxed_Memcmp_Test),
    pub delete: unsafe fn(*mut Atomicops_Relaxed_Memcmp_Test),
    pub SetUp: unsafe fn(*mut Atomicops_Relaxed_Memcmp_Test),
    pub TearDown: unsafe fn(*mut Atomicops_Relaxed_Memcmp_Test),
    pub TestBody: unsafe fn(*mut Atomicops_Relaxed_Memcmp_Test),
    pub Setup: unsafe fn(*mut Atomicops_Relaxed_Memcmp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Atomicops_Relaxed_Memcmp_Test_VTABLE: rt::Const<(rt::VTable<Atomicops_Relaxed_Memcmp_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Atomicops_Relaxed_Memcmp_Test_vtable {
            destroy: Atomicops_Relaxed_Memcmp_Test::dtor,
            delete: |p0| unsafe {
                Atomicops_Relaxed_Memcmp_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Atomicops_Relaxed_Memcmp_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Atomicops_Relaxed_Memcmp_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Atomicops_Relaxed_Memcmp_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kLen: usize = 50;
        rt::local!(arr1, [i8; 50]);
        rt::local!(arr1_same, [i8; 50]);
        rt::local!(arr2, [i8; 50]);
        for i in 0..kLen {
            let p_1 = (arr1_same as *mut i8).add(i);
            *p_1 = i as i8;
            *(arr1 as *mut i8).add(i) = *p_1;
            *(arr2 as *mut i8).add(i) = i.wrapping_add(1) as i8;
        }
        for offset in 0..kLen {
            let arr1p = (arr1 as *mut i8).add(offset) as *const i8;
            let arr1_samep = (arr1_same as *mut i8).add(offset) as *const i8;
            let arr2p = (arr2 as *mut i8).add(offset) as *const i8;
            let len = kLen.wrapping_sub(offset);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Relaxed_Memcmp(arr1p, arr1p, len));
            rt::check!(_cmp, V8_Fatal, c"0 == Relaxed_Memcmp(arr1p, arr1p, len)");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Relaxed_Memcmp(arr1p, arr1_samep, len));
            rt::check!(_cmp, V8_Fatal, c"0 == Relaxed_Memcmp(arr1p, arr1_samep, len)");
            let _cmp = CmpLTImpl_i32_i32(Relaxed_Memcmp(arr1p, arr2p, len), 0);
            rt::check!(_cmp, V8_Fatal, c"Relaxed_Memcmp(arr1p, arr2p, len) < 0");
            let _cmp = CmpGTImpl_i32_i32(Relaxed_Memcmp(arr2p, arr1p, len), 0);
            rt::check!(_cmp, V8_Fatal, c"Relaxed_Memcmp(arr2p, arr1p, len) > 0");
        }
    }
}

pub static Atomicops_Relaxed_Memcmp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Atomicops_Relaxed_Memcmp_Test_test_info_() {
    *Atomicops_Relaxed_Memcmp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f0b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Atomicops".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Relaxed_Memcmp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                291,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/atomicops-unittest.cc".as_ptr(),
                291,
            ),
            unique_ptr_f0b6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Atomicops_Relaxed_Memcmp_Test>>(TestFactoryImpl::<
                    Atomicops_Relaxed_Memcmp_Test,
                >::internal_new_c71b6(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Atomicops_Relaxed_Memcmp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
