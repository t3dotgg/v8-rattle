// Copyright 2005, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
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
// From third_party/googletest/src/googletest/src/gtest-internal-inl.h

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::imports::{__errno_location, close, strtoull, write};
use crate::lib::__algorithm::for_each::for_each;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AbstractSocketWriter, unique_ptr_DeathTestFactory, unique_ptr_InternalRunDeathTestFlag,
};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_Environment_ptr, vector_TestPartResult, vector_TestSuite_ptr, vector_TraceInfo,
    vector_i32,
};
use crate::lib::set::set_string;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::unordered_map::unordered_map_string_TestSuite_ptr;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EmptyTestEventListener, Environment, Environment_vtable, TestEventListener, TestEventListener_vtable,
    TestEventListeners, TestInfo, TestProperty, TestResult, TestSuite, TestSuite_vtable, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{
    StreamableToString_i32, StreamableToString_isize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResultReporterInterface,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTestFactory, InternalRunDeathTestFlag,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_filepath::FilePath;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::Random;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParameterizedTestSuiteRegistry, TypeParameterizedTestSuiteRegistry,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTEST_FATAL, GTEST_WARNING, GTestLog, IsDigit, Mutex, ThreadLocal,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_gtest_also_run_disabled_tests, FLAGS_gtest_break_on_failure, FLAGS_gtest_brief, FLAGS_gtest_catch_exceptions,
    FLAGS_gtest_color, FLAGS_gtest_fail_fast, FLAGS_gtest_filter, FLAGS_gtest_list_tests, FLAGS_gtest_output,
    FLAGS_gtest_print_time, FLAGS_gtest_print_utf8, FLAGS_gtest_random_seed,
    FLAGS_gtest_recreate_environments_when_repeating, FLAGS_gtest_repeat, FLAGS_gtest_shuffle,
    FLAGS_gtest_stack_trace_depth, FLAGS_gtest_stream_result_to, FLAGS_gtest_throw_on_failure, GetTimeInMillis, IsTrue,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    FLAGS_gtest_death_test_style, FLAGS_gtest_death_test_use_fork, FLAGS_gtest_internal_run_death_test,
    ParseInternalRunDeathTestFlag,
};

/// A valid random seed must be in [1, kMaxRandomSeed].
pub const kMaxRandomSeed: i32 = 99999;

/// Returns a random seed in range [1, kMaxRandomSeed] based on the
/// given --gtest_random_seed flag value.
#[inline]
pub unsafe fn GetRandomSeedFromFlag(random_seed_flag: i32) -> i32 {
    let raw_seed: u32 = if random_seed_flag == 0 { GetTimeInMillis() as u32 } else { random_seed_flag as u32 };
    // Normalizes the actual seed to range [1, kMaxRandomSeed] such that
    // it's easy to type.
    let normalized_seed = ((raw_seed.wrapping_sub(1) % kMaxRandomSeed as u32) as i32).wrapping_add(1);
    normalized_seed
}

/// Returns the first valid random seed after 'seed'.  The behavior is
/// undefined if 'seed' is invalid.  The seed after kMaxRandomSeed is
/// considered to be 1.
#[inline]
pub unsafe fn GetNextRandomSeed(seed: i32) -> i32 {
    if !IsTrue(1 <= seed && seed <= kMaxRandomSeed) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                132,
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    GTestLog::GetStream(t_1.live()),
                                    c"Condition 1 <= seed && seed <= kMaxRandomSeed failed. ".as_ptr(),
                                ),
                                c"Invalid random seed ".as_ptr(),
                            ),
                            seed,
                        ),
                        c" - must be in [1, ".as_ptr(),
                    ),
                    kMaxRandomSeed,
                ),
                c"].".as_ptr(),
            );
        }
    }
    let next_seed = seed.wrapping_add(1);
    if next_seed > kMaxRandomSeed { 1 } else { next_seed }
}

/// This class saves the values of all Google Test flags in its c'tor, and
/// restores them in its d'tor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestFlagSaver {
    /// Fields for saving the original values of flags.
    pub also_run_disabled_tests_: bool,
    pub break_on_failure_: bool,
    pub catch_exceptions_: bool,
    pub color_: basic_string<i8>,
    pub death_test_style_: basic_string<i8>,
    pub death_test_use_fork_: bool,
    pub fail_fast_: bool,
    pub filter_: basic_string<i8>,
    pub internal_run_death_test_: basic_string<i8>,
    pub list_tests_: bool,
    pub output_: basic_string<i8>,
    pub brief_: bool,
    pub print_time_: bool,
    pub print_utf8_: bool,
    pub random_seed_: i32,
    pub repeat_: i32,
    pub recreate_environments_when_repeating_: bool,
    pub shuffle_: bool,
    pub stack_trace_depth_: i32,
    pub stream_result_to_: basic_string<i8>,
    pub throw_on_failure_: bool,
}

impl GTestFlagSaver {
    /// The c'tor.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).color_);
        <basic_string<i8>>::ctor(&raw mut (*this).death_test_style_);
        <basic_string<i8>>::ctor(&raw mut (*this).filter_);
        <basic_string<i8>>::ctor(&raw mut (*this).internal_run_death_test_);
        <basic_string<i8>>::ctor(&raw mut (*this).output_);
        <basic_string<i8>>::ctor(&raw mut (*this).stream_result_to_);
        (*this).also_run_disabled_tests_ = *FLAGS_gtest_also_run_disabled_tests.p();
        (*this).break_on_failure_ = *FLAGS_gtest_break_on_failure.p();
        (*this).catch_exceptions_ = *FLAGS_gtest_catch_exceptions.p();
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).color_, FLAGS_gtest_color.p());
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).death_test_style_,
            FLAGS_gtest_death_test_style.p(),
        );
        (*this).death_test_use_fork_ = *FLAGS_gtest_death_test_use_fork.p();
        (*this).fail_fast_ = *FLAGS_gtest_fail_fast.p();
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).filter_, FLAGS_gtest_filter.p());
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).internal_run_death_test_,
            FLAGS_gtest_internal_run_death_test.p(),
        );
        (*this).list_tests_ = *FLAGS_gtest_list_tests.p();
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).output_, FLAGS_gtest_output.p());
        (*this).brief_ = *FLAGS_gtest_brief.p();
        (*this).print_time_ = *FLAGS_gtest_print_time.p();
        (*this).print_utf8_ = *FLAGS_gtest_print_utf8.p();
        (*this).random_seed_ = *FLAGS_gtest_random_seed.p();
        (*this).repeat_ = *FLAGS_gtest_repeat.p();
        (*this).recreate_environments_when_repeating_ = *FLAGS_gtest_recreate_environments_when_repeating.p();
        (*this).shuffle_ = *FLAGS_gtest_shuffle.p();
        (*this).stack_trace_depth_ = *FLAGS_gtest_stack_trace_depth.p();
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).stream_result_to_,
            FLAGS_gtest_stream_result_to.p(),
        );
        (*this).throw_on_failure_ = *FLAGS_gtest_throw_on_failure.p();
    }

    /// The d'tor is not virtual.  DO NOT INHERIT FROM THIS CLASS.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *FLAGS_gtest_also_run_disabled_tests.p() = (*this).also_run_disabled_tests_;
        *FLAGS_gtest_break_on_failure.p() = (*this).break_on_failure_;
        *FLAGS_gtest_catch_exceptions.p() = (*this).catch_exceptions_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_color.p(), &raw const (*this).color_);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            FLAGS_gtest_death_test_style.p(),
            &raw const (*this).death_test_style_,
        );
        *FLAGS_gtest_death_test_use_fork.p() = (*this).death_test_use_fork_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_filter.p(), &raw const (*this).filter_);
        *FLAGS_gtest_fail_fast.p() = (*this).fail_fast_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            FLAGS_gtest_internal_run_death_test.p(),
            &raw const (*this).internal_run_death_test_,
        );
        *FLAGS_gtest_list_tests.p() = (*this).list_tests_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(FLAGS_gtest_output.p(), &raw const (*this).output_);
        *FLAGS_gtest_brief.p() = (*this).brief_;
        *FLAGS_gtest_print_time.p() = (*this).print_time_;
        *FLAGS_gtest_print_utf8.p() = (*this).print_utf8_;
        *FLAGS_gtest_random_seed.p() = (*this).random_seed_;
        *FLAGS_gtest_repeat.p() = (*this).repeat_;
        *FLAGS_gtest_recreate_environments_when_repeating.p() = (*this).recreate_environments_when_repeating_;
        *FLAGS_gtest_shuffle.p() = (*this).shuffle_;
        *FLAGS_gtest_stack_trace_depth.p() = (*this).stack_trace_depth_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            FLAGS_gtest_stream_result_to.p(),
            &raw const (*this).stream_result_to_,
        );
        *FLAGS_gtest_throw_on_failure.p() = (*this).throw_on_failure_;
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).stream_result_to_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).output_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).internal_run_death_test_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).filter_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).death_test_style_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).color_);
    }
}

// STL container utilities.

/// Returns the number of elements in the given container that satisfy
/// the given predicate.
#[inline]
pub unsafe fn CountIf<T: Copy>(
    c: *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    predicate: Option<unsafe fn(*const T) -> bool>,
) -> i32 {
    // Implemented as an explicit loop since std::count_if() in libCstd on
    // Solaris has a non-standard signature.
    let mut count: i32 = 0;
    let mut it = __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin_const(c);
    while !__Cr_op_eq_T_T_1f82b::<*mut T>(it, __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end_const(c)) {
        if rt::known(predicate)(*it.op_deref()) {
            count = count.wrapping_add(1);
        }
        __wrap_iter::<*const *mut T>::__Cr_op_inc_9f5ff(&raw mut it);
    }
    count
}

#[inline]
pub unsafe fn CountIf_vector_TestPartResult_fn(
    c: *const vector_TestPartResult,
    predicate: Option<unsafe fn(*const TestPartResult) -> bool>,
) -> i32 {
    // Implemented as an explicit loop since std::count_if() in libCstd on
    // Solaris has a non-standard signature.
    let mut count: i32 = 0;
    let mut it = vector_TestPartResult::begin_const(c);
    while !__Cr_op_eq_T_T_1f82b::<TestPartResult>(it, vector_TestPartResult::end_const(c)) {
        if rt::known(predicate)(it.op_deref()) {
            count = count.wrapping_add(1);
        }
        __wrap_iter::<*const TestPartResult>::__Cr_op_inc_9f5ff(&raw mut it);
    }
    count
}

/// Applies a function/functor to each element in the container.
pub unsafe fn ForEach<T: Copy>(
    c: *const __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    functor: Option<unsafe fn(*mut T)>,
) {
    for_each::<T>(
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin_const(c),
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end_const(c),
        functor,
    );
}

/// Returns the i-th element of the vector, or default_value if i is not
/// in range [0, v.size()).
#[inline]
pub unsafe fn GetElementOr_i32(v: *const vector_i32, i: i32, default_value: i32) -> i32 {
    if i < 0 || i >= vector_i32::size(v) as i32 { default_value } else { *vector_i32::op_index_const(v, i as usize) }
}

/// Performs an in-place shuffle of a range of the vector's elements.
/// 'begin' and 'end' are element indices as an STL-style range;
/// i.e. [begin, end) are shuffled, where 'end' == size() means to
/// shuffle to the end of the vector.
pub unsafe fn ShuffleRange_i32(random: *mut Random, begin: i32, end: i32, v: *mut vector_i32) {
    let size = vector_i32::size(v) as i32;
    if !IsTrue(0 <= begin && begin <= size) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                305,
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    GTestLog::GetStream(t_1.live()),
                                    c"Condition 0 <= begin && begin <= size failed. ".as_ptr(),
                                ),
                                c"Invalid shuffle range start ".as_ptr(),
                            ),
                            begin,
                        ),
                        c": must be in range [0, ".as_ptr(),
                    ),
                    size,
                ),
                c"].".as_ptr(),
            );
        }
    }
    if !IsTrue(begin <= end && end <= size) {
        {
            rt::temp!(t_2, GTestLog);
            GTestLog::ctor(
                t_2.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                308,
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_i32(
                                    op_shl_char_traits_i8_i8_ptr(
                                        op_shl_char_traits_i8_i8_ptr(
                                            GTestLog::GetStream(t_2.live()),
                                            c"Condition begin <= end && end <= size failed. ".as_ptr(),
                                        ),
                                        c"Invalid shuffle range finish ".as_ptr(),
                                    ),
                                    end,
                                ),
                                c": must be in range [".as_ptr(),
                            ),
                            begin,
                        ),
                        c", ".as_ptr(),
                    ),
                    size,
                ),
                c"].".as_ptr(),
            );
        }
    }
    // Fisher-Yates shuffle, from
    // https://en.wikipedia.org/wiki/Fisher-Yates_shuffle
    let mut range_width = end.wrapping_sub(begin);
    while range_width >= 2 {
        let last_in_range = begin.wrapping_add(range_width).wrapping_sub(1);
        let selected = begin.wrapping_add(Random::Generate(random, range_width as u32) as i32);
        __Cr_swap_T_T_41_4e003::<i32>(
            vector_i32::op_index(v, selected as usize),
            vector_i32::op_index(v, last_in_range as usize),
        );
        range_width = range_width.wrapping_sub(1);
    }
}

/// Performs an in-place shuffle of the vector's elements.
#[inline]
pub unsafe fn Shuffle_i32(random: *mut Random, v: *mut vector_i32) {
    ShuffleRange_i32(random, 0, vector_i32::size(v) as i32, v);
}

/// A function for deleting an object.  Handy for being used as a
/// functor.
pub unsafe fn Delete_Environment(x: *mut Environment) {
    if !x.is_null() {
        ((**(x as *const *const Environment_vtable)).delete)(x);
    }
}

pub unsafe fn Delete_TestEventListener(x: *mut TestEventListener) {
    if !x.is_null() {
        ((**(x as *const *const TestEventListener_vtable)).delete)(x);
    }
}

pub unsafe fn Delete_TestInfo(x: *mut TestInfo) {
    if !x.is_null() {
        TestInfo::dtor(x);
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn Delete_TestSuite(x: *mut TestSuite) {
    if !x.is_null() {
        ((**(x as *const *const TestSuite_vtable)).delete)(x);
    }
}

/// A predicate that checks the key of a TestProperty against a known key.
///
/// TestPropertyKeyIs is copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPropertyKeyIs {
    pub key_: basic_string<i8>,
}

impl rt::Destroy for TestPropertyKeyIs {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPropertyKeyIs) { TestPropertyKeyIs::dtor(this) }
}

impl TestPropertyKeyIs {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).key_); }

    /// Constructor.
    ///
    /// TestPropertyKeyIs has NO default constructor.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, key: *const basic_string<i8>) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).key_, key);
    }

    /// Returns true if and only if the test name of test property matches on key_.
    #[inline]
    pub unsafe fn call(this: *const Self, test_property: *const TestProperty) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(&raw const (*this).key_, TestProperty::key(test_property))
    }
}

/// Class UnitTestOptions.
///
/// This class contains functions for processing options the user
/// specifies when running the tests.  It has only static members.
///
/// In most cases, the user can specify an option using either an
/// environment variable or a command line flag.  E.g. you can set the
/// test filter using either GTEST_FILTER or --gtest_filter.  If both
/// the variable and the flag are present, the latter overrides the
/// former.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestOptions {
    pub _empty: u8,
}

/// The role interface for getting the OS stack trace as a string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetterInterface_vtable {
    pub destroy: unsafe fn(*mut OsStackTraceGetterInterface),
    pub delete: unsafe fn(*mut OsStackTraceGetterInterface),
    pub CurrentStackTrace: unsafe fn(*mut basic_string<i8>, *mut OsStackTraceGetterInterface, i32, i32),
    pub UponLeavingGTest: unsafe fn(*mut OsStackTraceGetterInterface),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetterInterface {
    pub vptr: *const rt::Table,
}

pub static OsStackTraceGetterInterface_VTABLE: rt::Const<(rt::VTable<OsStackTraceGetterInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OsStackTraceGetterInterface_vtable {
            destroy: OsStackTraceGetterInterface::dtor,
            delete: |p0| unsafe {
                OsStackTraceGetterInterface::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CurrentStackTrace: |p0, p1, p2, p3| rt::pure_virtual(),
            UponLeavingGTest: |p0| rt::pure_virtual(),
        },
    },));

impl OsStackTraceGetterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const OsStackTraceGetterInterface_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// A working implementation of the OsStackTraceGetterInterface interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetter {
    pub base: OsStackTraceGetterInterface,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetter_vtable {
    pub destroy: unsafe fn(*mut OsStackTraceGetter),
    pub delete: unsafe fn(*mut OsStackTraceGetter),
    pub CurrentStackTrace: unsafe fn(*mut basic_string<i8>, *mut OsStackTraceGetter, i32, i32),
    pub UponLeavingGTest: unsafe fn(*mut OsStackTraceGetter),
}

pub static OsStackTraceGetter_VTABLE: rt::Const<(rt::VTable<OsStackTraceGetter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OsStackTraceGetter_vtable {
            destroy: OsStackTraceGetter::dtor,
            delete: |p0| unsafe {
                OsStackTraceGetter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            CurrentStackTrace: OsStackTraceGetter::CurrentStackTrace,
            UponLeavingGTest: OsStackTraceGetter::UponLeavingGTest,
        },
    },));

impl OsStackTraceGetter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OsStackTraceGetterInterface::dtor(this as *mut OsStackTraceGetterInterface); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: OsStackTraceGetterInterface::new() };
        this.base.vptr = &raw const OsStackTraceGetter_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

/// Information about a Google Test trace point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInfo {
    pub file: *const i8,
    pub line: i32,
    pub message: basic_string<i8>,
}

impl rt::Destroy for TraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceInfo) { TraceInfo::dtor(this) }
}

impl TraceInfo {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).message); }

    #[inline]
    pub unsafe fn internal_ctor_TraceInfo_ref_563be(this: *mut Self, p1: *const Self) {
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn internal_ctor_TraceInfo_ref_93d7a(this: *mut Self, p1: *mut Self) {
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message); }
}

/// This is the default global test part result reporter used in UnitTestImpl.
/// This class should only be used by UnitTestImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub unit_test_: *mut UnitTestImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalTestPartResultReporter_vtable {
    pub destroy: unsafe fn(*mut DefaultGlobalTestPartResultReporter),
    pub delete: unsafe fn(*mut DefaultGlobalTestPartResultReporter),
    pub ReportTestPartResult: unsafe fn(*mut DefaultGlobalTestPartResultReporter, *const TestPartResult),
}

pub static DefaultGlobalTestPartResultReporter_VTABLE: rt::Const<(
    rt::VTable<DefaultGlobalTestPartResultReporter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultGlobalTestPartResultReporter_vtable {
        destroy: DefaultGlobalTestPartResultReporter::dtor,
        delete: |p0| unsafe {
            DefaultGlobalTestPartResultReporter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReportTestPartResult: DefaultGlobalTestPartResultReporter::ReportTestPartResult,
    },
},));

impl DefaultGlobalTestPartResultReporter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestPartResultReporterInterface::dtor(this as *mut TestPartResultReporterInterface);
    }
}

/// This is the default per thread test part result reporter used in
/// UnitTestImpl. This class should only be used by UnitTestImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPerThreadTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub unit_test_: *mut UnitTestImpl,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPerThreadTestPartResultReporter_vtable {
    pub destroy: unsafe fn(*mut DefaultPerThreadTestPartResultReporter),
    pub delete: unsafe fn(*mut DefaultPerThreadTestPartResultReporter),
    pub ReportTestPartResult: unsafe fn(*mut DefaultPerThreadTestPartResultReporter, *const TestPartResult),
}

pub static DefaultPerThreadTestPartResultReporter_VTABLE: rt::Const<(
    rt::VTable<DefaultPerThreadTestPartResultReporter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPerThreadTestPartResultReporter_vtable {
        destroy: DefaultPerThreadTestPartResultReporter::dtor,
        delete: |p0| unsafe {
            DefaultPerThreadTestPartResultReporter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        ReportTestPartResult: DefaultPerThreadTestPartResultReporter::ReportTestPartResult,
    },
},));

impl DefaultPerThreadTestPartResultReporter {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestPartResultReporterInterface::dtor(this as *mut TestPartResultReporterInterface);
    }
}

/// The private implementation of the UnitTest class.  We don't protect
/// the methods under a mutex, as this class is not accessible by a
/// user and the UnitTest class that delegates work to this class does
/// proper locking.
/// class UnitTestImpl
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestImpl_vtable {
    pub destroy: unsafe fn(*mut UnitTestImpl),
    pub delete: unsafe fn(*mut UnitTestImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestImpl {
    pub vptr: *const rt::Table,
    /// The UnitTest object that owns this implementation object.
    pub parent_: *mut UnitTest,
    /// The working directory when the first TEST() or TEST_F() was
    /// executed.
    pub original_working_dir_: FilePath,
    /// The default test part result reporters.
    pub default_global_test_part_result_reporter_: DefaultGlobalTestPartResultReporter,
    pub default_per_thread_test_part_result_reporter_: DefaultPerThreadTestPartResultReporter,
    /// Points to (but doesn't own) the global test part result reporter.
    pub global_test_part_result_reporter_: *mut TestPartResultReporterInterface,
    /// Protects read and write access to global_test_part_result_reporter_.
    pub global_test_part_result_reporter_mutex_: Mutex,
    /// Points to (but doesn't own) the per-thread test part result reporter.
    pub per_thread_test_part_result_reporter_: ThreadLocal<*mut TestPartResultReporterInterface>,
    /// The vector of environments that need to be set-up/torn-down
    /// before/after the tests are run.
    pub environments_: vector_Environment_ptr,
    /// The vector of TestSuites in their original order.  It owns the
    /// elements in the vector.
    pub test_suites_: vector_TestSuite_ptr,
    /// The set of TestSuites by name.
    pub test_suites_by_name_: unordered_map_string_TestSuite_ptr,
    /// Provides a level of indirection for the test suite list to allow
    /// easy shuffling and restoring the test suite order.  The i-th
    /// element of this vector is the index of the i-th test suite in the
    /// shuffled order.
    pub test_suite_indices_: vector_i32,
    /// ParameterizedTestRegistry object used to register value-parameterized
    /// tests.
    pub parameterized_test_registry_: ParameterizedTestSuiteRegistry,
    pub type_parameterized_test_registry_: TypeParameterizedTestSuiteRegistry,
    /// The set holding the name of parameterized
    /// test suites that may go uninstantiated.
    pub ignored_parameterized_test_suites_: set_string,
    /// Indicates whether RegisterParameterizedTests() has been called already.
    pub parameterized_tests_registered_: bool,
    /// Index of the last death test suite registered.  Initially -1.
    pub last_death_test_suite_: i32,
    /// This points to the TestSuite for the currently running test.  It
    /// changes as Google Test goes through one test suite after another.
    /// When no test is running, this is set to NULL and Google Test
    /// stores assertion results in ad_hoc_test_result_.  Initially NULL.
    pub current_test_suite_: *mut TestSuite,
    /// This points to the TestInfo for the currently running test.  It
    /// changes as Google Test goes through one test after another.  When
    /// no test is running, this is set to NULL and Google Test stores
    /// assertion results in ad_hoc_test_result_.  Initially NULL.
    pub current_test_info_: *mut TestInfo,
    /// Normally, a user only writes assertions inside a TEST or TEST_F,
    /// or inside a function called by a TEST or TEST_F.  Since Google
    /// Test keeps track of which test is current running, it can
    /// associate such an assertion with the test it belongs to.
    ///
    /// If an assertion is encountered when no TEST or TEST_F is running,
    /// Google Test attributes the assertion result to an imaginary "ad hoc"
    /// test, and records the result in ad_hoc_test_result_.
    pub ad_hoc_test_result_: TestResult,
    /// The list of event listeners that can be used to track events inside
    /// Google Test.
    pub listeners_: TestEventListeners,
    /// The OS stack trace getter.  Will be deleted when the UnitTest
    /// object is destructed.  By default, an OsStackTraceGetter is used,
    /// but the user can set this field to use a custom getter if that is
    /// desired.
    pub os_stack_trace_getter_: *mut OsStackTraceGetterInterface,
    /// True if and only if PostFlagParsingInit() has been called.
    pub post_flag_parse_init_performed_: bool,
    /// The random number seed used at the beginning of the test run.
    pub random_seed_: i32,
    /// Our random number generator.
    pub random_: Random,
    /// The time of the test program start, in ms from the start of the
    /// UNIX epoch.
    pub start_timestamp_: isize,
    /// How long the test took to run, in milliseconds.
    pub elapsed_time_: isize,
    /// The decomposed components of the gtest_internal_run_death_test flag,
    /// parsed when RUN_ALL_TESTS is called.
    pub internal_run_death_test_flag_: unique_ptr_InternalRunDeathTestFlag,
    pub death_test_factory_: unique_ptr_DeathTestFactory,
    /// A per-thread stack of traces created by the SCOPED_TRACE() macro.
    pub gtest_trace_stack_: ThreadLocal<vector_TraceInfo>,
    /// The value of GTEST_FLAG(catch_exceptions) at the moment RunAllTests()
    /// starts.
    pub catch_exceptions_: bool,
}

pub static UnitTestImpl_VTABLE: rt::Const<(rt::VTable<UnitTestImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnitTestImpl_vtable {
        destroy: UnitTestImpl::dtor,
        delete: |p0| unsafe {
            UnitTestImpl::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl UnitTestImpl {
    /// Gets the time of the test program start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp_ }

    /// Gets the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time_ }

    /// Returns true if and only if the unit test passed (i.e. all test suites
    /// passed).
    #[inline]
    pub unsafe fn Passed(this: *const Self) -> bool { !Self::Failed(this) }

    /// Returns true if and only if the unit test failed (i.e. some test suite
    /// failed or something outside of all tests failed).
    #[inline]
    pub unsafe fn Failed(this: *const Self) -> bool {
        Self::failed_test_suite_count(this) > 0 || TestResult::Failed(Self::ad_hoc_test_result(this))
    }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    #[inline]
    pub unsafe fn GetTestSuite(this: *const Self, i: i32) -> *const TestSuite {
        let index = GetElementOr_i32(&raw const (*this).test_suite_indices_, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestSuite>()
        } else {
            *vector_TestSuite_ptr::op_index_const(&raw const (*this).test_suites_, index as usize)
        }
    }

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn GetTestCase(this: *const Self, i: i32) -> *const TestSuite { Self::GetTestSuite(this, i) }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    #[inline]
    pub unsafe fn GetMutableSuiteCase(this: *mut Self, i: i32) -> *mut TestSuite {
        let index = GetElementOr_i32(&raw const (*this).test_suite_indices_, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestSuite>()
        } else {
            *vector_TestSuite_ptr::op_index(&raw mut (*this).test_suites_, index as usize)
        }
    }

    /// Provides access to the event listener list.
    #[inline]
    pub unsafe fn listeners(this: *mut Self) -> *mut TestEventListeners { &raw mut (*this).listeners_ }

    /// Returns the TestResult for the ad hoc test.
    #[inline]
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult { &raw const (*this).ad_hoc_test_result_ }

    /// Adds a TestInfo to the unit test.
    ///
    /// Arguments:
    ///
    ///   set_up_tc:    pointer to the function that sets up the test suite
    ///   tear_down_tc: pointer to the function that tears down the test suite
    ///   test_info:    the TestInfo object
    #[inline]
    pub unsafe fn AddTestInfo(
        this: *mut Self,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
        test_info: *mut TestInfo,
    ) {
        // In order to support thread-safe death tests, we need to
        // remember the original working directory when the test program
        // was first invoked.  We cannot do this in RUN_ALL_TESTS(), as
        // the user may have changed the current directory before calling
        // RUN_ALL_TESTS().  Therefore we capture the current directory in
        // AddTestInfo(), which is called to register a TEST or TEST_F
        // before main() is reached.
        if FilePath::IsEmpty(&raw const (*this).original_working_dir_) {
            {
                rt::temp!(t_1, FilePath);
                FilePath::GetCurrentDir(t_1.p());
                FilePath::op_assign(&raw mut (*this).original_working_dir_, t_1.live());
            }
            if !IsTrue(!FilePath::IsEmpty(&raw const (*this).original_working_dir_)) {
                {
                    rt::temp!(t_2, GTestLog);
                    GTestLog::ctor(
                        t_2.p(),
                        GTEST_FATAL,
                        c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                        685,
                    );
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            GTestLog::GetStream(t_2.live()),
                            c"Condition !original_working_dir_.IsEmpty() failed. ".as_ptr(),
                        ),
                        c"Failed to get the current working directory.".as_ptr(),
                    );
                }
            }
        }
        TestSuite::AddTestInfo(
            Self::GetTestSuite_string_ref(
                this,
                &raw const (*test_info).test_suite_name_,
                TestInfo::type_param(test_info),
                set_up_tc,
                tear_down_tc,
            ),
            test_info,
        );
    }

    /// Returns ParameterizedTestSuiteRegistry object used to keep track of
    /// value-parameterized tests and instantiate and register them.
    #[inline]
    pub unsafe fn parameterized_test_registry(this: *mut Self) -> *mut ParameterizedTestSuiteRegistry {
        &raw mut (*this).parameterized_test_registry_
    }

    #[inline]
    pub unsafe fn ignored_parameterized_test_suites(this: *mut Self) -> *mut set_string {
        &raw mut (*this).ignored_parameterized_test_suites_
    }

    /// Returns TypeParameterizedTestSuiteRegistry object used to keep track of
    /// type-parameterized tests and instantiations of them.
    #[inline]
    pub unsafe fn type_parameterized_test_registry(this: *mut Self) -> *mut TypeParameterizedTestSuiteRegistry {
        &raw mut (*this).type_parameterized_test_registry_
    }

    /// Clears the results of all tests, except the ad hoc tests.
    #[inline]
    pub unsafe fn ClearNonAdHocTestResult(this: *mut Self) {
        ForEach::<TestSuite>(&raw const (*this).test_suites_, Some(TestSuite::ClearTestSuiteResult));
    }
}

pub type UnitTestImpl_ReactionToSharding = u32;
impl UnitTestImpl {
    pub const HONOR_SHARDING_PROTOCOL: UnitTestImpl_ReactionToSharding = 0;
    pub const IGNORE_SHARDING_PROTOCOL: UnitTestImpl_ReactionToSharding = 1;

    #[inline]
    pub unsafe fn current_test_suite(this: *const Self) -> *const TestSuite { (*this).current_test_suite_ }

    #[inline]
    pub unsafe fn current_test_info(this: *mut Self) -> *mut TestInfo { (*this).current_test_info_ }

    #[inline]
    pub unsafe fn current_test_info_const(this: *const Self) -> *const TestInfo { (*this).current_test_info_ }

    /// Returns the vector of environments that need to be set-up/torn-down
    /// before/after the tests are run.
    #[inline]
    pub unsafe fn environments(this: *mut Self) -> *mut vector_Environment_ptr { &raw mut (*this).environments_ }

    /// Getters for the per-thread Google Test trace stack.
    #[inline]
    pub unsafe fn gtest_trace_stack(this: *mut Self) -> *mut vector_TraceInfo {
        ThreadLocal::<vector_TraceInfo>::internal_pointer_0fa91(&raw mut (*this).gtest_trace_stack_)
    }

    #[inline]
    pub unsafe fn InitDeathTestSubprocessControlInfo(this: *mut Self) {
        unique_ptr_InternalRunDeathTestFlag::reset_InternalRunDeathTestFlag_ptr(
            &raw mut (*this).internal_run_death_test_flag_,
            ParseInternalRunDeathTestFlag(),
        );
    }

    /// Returns a pointer to the parsed --gtest_internal_run_death_test
    /// flag, or NULL if that flag was not specified.
    /// This information is useful only in a death test child process.
    /// Must not be called before a call to InitGoogleTest.
    #[inline]
    pub unsafe fn internal_run_death_test_flag(this: *const Self) -> *const InternalRunDeathTestFlag {
        (*this).internal_run_death_test_flag_.get()
    }

    /// Returns a pointer to the current death test factory.
    #[inline]
    pub unsafe fn death_test_factory(this: *mut Self) -> *mut DeathTestFactory { (*this).death_test_factory_.get() }

    /// Gets the random seed used at the start of the current test iteration.
    #[inline]
    pub unsafe fn random_seed(this: *const Self) -> i32 { (*this).random_seed_ }

    /// Gets the random number generator.
    #[inline]
    pub unsafe fn random(this: *mut Self) -> *mut Random { &raw mut (*this).random_ }

    /// Returns the value of GTEST_FLAG(catch_exceptions) at the moment
    /// UnitTest::Run() starts.
    #[inline]
    pub unsafe fn catch_exceptions(this: *const Self) -> bool { (*this).catch_exceptions_ }

    /// Used by UnitTest::Run() to capture the state of
    /// GTEST_FLAG(catch_exceptions) at the moment it starts.
    #[inline]
    pub unsafe fn set_catch_exceptions(this: *mut Self, value: bool) { (*this).catch_exceptions_ = value; }

    /// Sets the TestSuite object for the test that's currently running.
    #[inline]
    pub unsafe fn set_current_test_suite(this: *mut Self, a_current_test_suite: *mut TestSuite) {
        (*this).current_test_suite_ = a_current_test_suite;
    }

    /// Sets the TestInfo object for the test that's currently running.  If
    /// current_test_info is NULL, the assertion results will be stored in
    /// ad_hoc_test_result_.
    #[inline]
    pub unsafe fn set_current_test_info(this: *mut Self, a_current_test_info: *mut TestInfo) {
        (*this).current_test_info_ = a_current_test_info;
    }
}

/// Convenience function for accessing the global UnitTest
/// implementation object.
#[inline]
pub unsafe fn GetUnitTestImpl() -> *mut UnitTestImpl { UnitTest::impl_(UnitTest::GetInstance()) }

/// Attempts to parse a string into a positive integer pointed to by the
/// number parameter.  Returns true if that is possible.
/// GTEST_HAS_DEATH_TEST implies that we have ::std::string, so we can use
/// it here.
pub unsafe fn ParseNaturalNumber_i32(str_: *const basic_string<i8>, number: *mut i32) -> bool {
    // Fail fast if the given string does not begin with a digit;
    // this bypasses strtoXXX's "optional leading whitespace and plus
    // or minus sign" semantics, which are undesirable here.
    if <basic_string<i8>>::__Cr_empty_const_672c8(str_)
        || !IsDigit(*<basic_string<i8>>::__Cr_op_index_usize_const_95e27(str_, 0))
    {
        return false;
    }
    *__errno_location() = 0;
    let mut end = std::ptr::null_mut::<i8>();
    // BiggestConvertible is the largest integer type that system-provided
    // string-to-number conversion routines can return.
    let parsed = strtoull(<basic_string<i8>>::__Cr_c_str_const_e0295(str_), &raw mut end, 10); // NOLINT
    let parse_success = *end == 0 && *__errno_location() == 0;
    if !IsTrue(size_of::<i32>() <= size_of::<u64>()) {
        {
            rt::temp!(t_1, GTestLog);
            GTestLog::ctor(
                t_1.p(),
                GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                1018,
            );
            op_shl_char_traits_i8_i8_ptr(
                GTestLog::GetStream(t_1.live()),
                c"Condition sizeof(Integer) <= sizeof(parsed) failed. ".as_ptr(),
            );
        }
    }
    let result = parsed as i32;
    if parse_success && result as u64 == parsed {
        *number = result;
        return true;
    }
    false
}

/// Streams test results to the given port on the given host machine.
/// class StreamingListener
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListener {
    pub base: EmptyTestEventListener,
    pub socket_writer_: unique_ptr_AbstractSocketWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListener_vtable {
    pub destroy: unsafe fn(*mut StreamingListener),
    pub delete: unsafe fn(*mut StreamingListener),
    pub OnTestProgramStart: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut StreamingListener, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut StreamingListener, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut StreamingListener, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut StreamingListener, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut StreamingListener, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut StreamingListener, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut StreamingListener, *const UnitTest),
}

pub static StreamingListener_VTABLE: rt::Const<(rt::VTable<StreamingListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingListener_vtable {
            destroy: StreamingListener::dtor,
            delete: |p0| unsafe {
                StreamingListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: StreamingListener::OnTestProgramStart,
            OnTestIterationStart: StreamingListener::OnTestIterationStart,
            OnEnvironmentsSetUpStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsSetUpEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestSuiteStart: StreamingListener::OnTestSuiteStart,
            OnTestCaseStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestStart: StreamingListener::OnTestStart,
            OnTestDisabled: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestDisabled(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestPartResult: StreamingListener::OnTestPartResult,
            OnTestEnd: StreamingListener::OnTestEnd,
            OnTestSuiteEnd: StreamingListener::OnTestSuiteEnd,
            OnTestCaseEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationEnd: StreamingListener::OnTestIterationEnd,
            OnTestProgramEnd: StreamingListener::OnTestProgramEnd,
        },
    },));

impl StreamingListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const StreamingListener_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_AbstractSocketWriter::__Cr_dtor_6f366(&raw mut (*this).socket_writer_);
        EmptyTestEventListener::dtor(this as *mut EmptyTestEventListener);
    }
}

/// Abstract base class for writing strings to a socket.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListener_AbstractSocketWriter_vtable {
    pub destroy: unsafe fn(*mut StreamingListener_AbstractSocketWriter),
    pub delete: unsafe fn(*mut StreamingListener_AbstractSocketWriter),
    pub Send_: unsafe fn(*mut StreamingListener_AbstractSocketWriter, *const basic_string<i8>),
    pub CloseConnection: unsafe fn(*mut StreamingListener_AbstractSocketWriter),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListener_AbstractSocketWriter {
    pub vptr: *const rt::Table,
}

pub static StreamingListener_AbstractSocketWriter_VTABLE: rt::Const<(
    rt::VTable<StreamingListener_AbstractSocketWriter_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StreamingListener_AbstractSocketWriter_vtable {
        destroy: StreamingListener_AbstractSocketWriter::dtor,
        delete: |p0| unsafe {
            StreamingListener_AbstractSocketWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Send_: |p0, p1| rt::pure_virtual(),
        CloseConnection: StreamingListener_AbstractSocketWriter::CloseConnection,
    },
},));

impl StreamingListener_AbstractSocketWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const StreamingListener_AbstractSocketWriter_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Closes the socket.
    #[inline]
    pub unsafe fn CloseConnection(this: *mut Self) {}

    /// Sends a string and a newline to the socket.
    #[inline]
    pub unsafe fn SendLn(this: *mut Self, message: *const basic_string<i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            StreamingListener_SocketWriter::Send_(this as *mut StreamingListener_SocketWriter, {
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), message, c"\n".as_ptr());
                t_1.live()
            });
        }
    }
}

/// Concrete class for actually writing strings to a socket.
/// class SocketWriter
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListener_SocketWriter {
    pub base: StreamingListener_AbstractSocketWriter,
    /// socket file descriptor
    pub sockfd_: i32,
    pub host_name_: basic_string<i8>,
    pub port_num_: basic_string<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListener_SocketWriter_vtable {
    pub destroy: unsafe fn(*mut StreamingListener_SocketWriter),
    pub delete: unsafe fn(*mut StreamingListener_SocketWriter),
    pub Send_: unsafe fn(*mut StreamingListener_SocketWriter, *const basic_string<i8>),
    pub CloseConnection: unsafe fn(*mut StreamingListener_SocketWriter),
}

pub static StreamingListener_SocketWriter_VTABLE: rt::Const<(rt::VTable<StreamingListener_SocketWriter_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingListener_SocketWriter_vtable {
            destroy: StreamingListener_SocketWriter::dtor,
            delete: |p0| unsafe {
                StreamingListener_SocketWriter::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Send_: StreamingListener_SocketWriter::Send_,
            CloseConnection: StreamingListener_SocketWriter::CloseConnection,
        },
    },));

impl StreamingListener_SocketWriter {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, host: *const basic_string<i8>, port: *const basic_string<i8>) {
        *(this as *mut StreamingListener_AbstractSocketWriter) = StreamingListener_AbstractSocketWriter::new();
        (*this).base.vptr = &raw const StreamingListener_SocketWriter_VTABLE.0.0.slots as *const rt::Table;
        (*this).sockfd_ = -1;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).host_name_, host);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).port_num_, port);
        Self::MakeConnection(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StreamingListener_SocketWriter_VTABLE.0.0.slots as *const rt::Table;
        if (*this).sockfd_ != -1 {
            Self::CloseConnection(this);
        }
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).port_num_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).host_name_);
        StreamingListener_AbstractSocketWriter::dtor(this as *mut StreamingListener_AbstractSocketWriter);
    }

    /// Sends a string to the socket.
    #[inline]
    pub unsafe fn Send_(this: *mut Self, message: *const basic_string<i8>) {
        if !IsTrue((*this).sockfd_ != -1) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                    1087,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        GTestLog::GetStream(t_1.live()),
                        c"Condition sockfd_ != -1 failed. ".as_ptr(),
                    ),
                    c"Send() can be called only when there is a connection.".as_ptr(),
                );
            }
        }
        let len = <basic_string<i8>>::__Cr_length_const_f9999(message);
        if write((*this).sockfd_, <basic_string<i8>>::__Cr_c_str_const_e0295(message) as *const rt::c_void, len)
            != len as isize
        {
            {
                rt::temp!(t_2, GTestLog);
                GTestLog::ctor(
                    t_2.p(),
                    GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                    1092,
                );
                op_shl_i8_char_traits_i8_allocator_i8(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_i8_char_traits_i8_allocator_i8(
                            op_shl_char_traits_i8_i8_ptr(
                                GTestLog::GetStream(t_2.live()),
                                c"stream_result_to: failed to stream to ".as_ptr(),
                            ),
                            &raw const (*this).host_name_,
                        ),
                        c":".as_ptr(),
                    ),
                    &raw const (*this).port_num_,
                );
            }
        }
    }

    /// Closes the socket.
    #[inline]
    pub unsafe fn CloseConnection(this: *mut Self) {
        if !IsTrue((*this).sockfd_ != -1) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                    1103,
                );
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        GTestLog::GetStream(t_1.live()),
                        c"Condition sockfd_ != -1 failed. ".as_ptr(),
                    ),
                    c"CloseConnection() can be called only when there is a connection.".as_ptr(),
                );
            }
        }
        close((*this).sockfd_);
        (*this).sockfd_ = -1;
    }
}

impl StreamingListener {
    #[inline]
    pub unsafe fn new(host: *const basic_string<i8>, port: *const basic_string<i8>) -> Self {
        let mut this = Self {
            base: EmptyTestEventListener::new(),
            socket_writer_: unique_ptr_AbstractSocketWriter::new_165({
                let p_1 = rt::operator_new(size_of::<StreamingListener_SocketWriter>())
                    as *mut StreamingListener_SocketWriter;
                StreamingListener_SocketWriter::ctor(p_1, host, port);
                p_1
            }
                as *mut StreamingListener_AbstractSocketWriter),
        };
        this.base.base.vptr = &raw const StreamingListener_VTABLE.0.0.slots as *const rt::Table;
        Self::Start(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn OnTestProgramStart(this: *mut Self, p1: *const UnitTest) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"event=TestProgramStart".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::SendLn(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn OnTestProgramEnd(this: *mut Self, unit_test: *const UnitTest) {
        // Note that Google Test current only report elapsed time for each
        // test iteration, not for the entire test program.
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"event=TestProgramEnd&passed=".as_ptr(), {
                Self::FormatBool(t_2.p(), this, UnitTest::Passed(unit_test));
                t_2.live()
            });
            Self::SendLn(this, t_1.live());
        }
        // Notify the streaming server to stop.
        let this_3 = (*this).socket_writer_.op_arrow();
        ((**(this_3 as *const *const StreamingListener_AbstractSocketWriter_vtable)).CloseConnection)(this_3);
    }

    #[inline]
    pub unsafe fn OnTestIterationStart(this: *mut Self, p1: *const UnitTest, iteration: i32) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_3740(t_1.p(), c"event=TestIterationStart&iteration=".as_ptr(), {
                StreamableToString_i32(t_2.p(), &raw const iteration);
                t_2.live()
            });
            Self::SendLn(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn OnTestIterationEnd(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_7 = rt::room!(isize);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_4.p(),
                                        c"event=TestIterationEnd&passed=".as_ptr(),
                                        {
                                            Self::FormatBool(t_5.p(), this, UnitTest::Passed(unit_test));
                                            t_5.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"&elapsed_time=".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            StreamableToString_isize(t_6.p(), {
                                t_7 = UnitTest::elapsed_time(unit_test);
                                &raw const t_7
                            });
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"ms".as_ptr(),
            );
            Self::SendLn(this, t_1.live());
        }
    }

    /// Note that "event=TestCaseStart" is a wire format and has to remain
    /// "case" for compatibility
    #[inline]
    pub unsafe fn OnTestSuiteStart(this: *mut Self, test_suite: *const TestSuite) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"event=TestCaseStart&name=".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                TestSuite::name(test_suite),
            );
            Self::SendLn(this, t_1.live());
        }
    }

    /// Note that "event=TestCaseEnd" is a wire format and has to remain
    /// "case" for compatibility
    #[inline]
    pub unsafe fn OnTestSuiteEnd(this: *mut Self, test_suite: *const TestSuite) {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_7 = rt::room!(isize);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_4.p(),
                                        c"event=TestCaseEnd&passed=".as_ptr(),
                                        {
                                            Self::FormatBool(t_5.p(), this, TestSuite::Passed(test_suite));
                                            t_5.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"&elapsed_time=".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            StreamableToString_isize(t_6.p(), {
                                t_7 = TestSuite::elapsed_time(test_suite);
                                &raw const t_7
                            });
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"ms".as_ptr(),
            );
            Self::SendLn(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn OnTestStart(this: *mut Self, test_info: *const TestInfo) {
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"event=TestStart&name=".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                TestInfo::name(test_info),
            );
            Self::SendLn(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn OnTestEnd(this: *mut Self, test_info: *const TestInfo) {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_7 = rt::room!(isize);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(
                                        t_4.p(),
                                        c"event=TestEnd&passed=".as_ptr(),
                                        {
                                            Self::FormatBool(
                                                t_5.p(),
                                                this,
                                                TestResult::Passed(TestInfo::result(test_info)),
                                            );
                                            t_5.live()
                                        },
                                    );
                                    t_4.live()
                                },
                                c"&elapsed_time=".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            StreamableToString_isize(t_6.p(), {
                                t_7 = TestResult::elapsed_time(TestInfo::result(test_info));
                                &raw const t_7
                            });
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"ms".as_ptr(),
            );
            Self::SendLn(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn OnTestPartResult(this: *mut Self, test_part_result: *const TestPartResult) {
        let mut file_name = TestPartResult::file_name(test_part_result);
        if file_name.is_null() {
            file_name = rt::EMPTY.as_ptr();
        }
        {
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_9 = rt::room!(i32);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                        t_4.p(),
                                        {
                                            op_add_i8_char_traits_i8_allocator_i8_3740(
                                                t_5.p(),
                                                c"event=TestPartResult&file=".as_ptr(),
                                                {
                                                    Self::UrlEncode(t_6.p(), file_name);
                                                    t_6.live()
                                                },
                                            );
                                            t_5.live()
                                        },
                                        c"&line=".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                {
                                    StreamableToString_i32(t_7.p(), {
                                        t_9 = TestPartResult::line_number(test_part_result);
                                        &raw const t_9
                                    });
                                    t_7.live()
                                },
                            );
                            t_3.live()
                        },
                        c"&message=".as_ptr(),
                    );
                    t_2.live()
                },
                {
                    Self::UrlEncode(t_8.p(), TestPartResult::message(test_part_result));
                    t_8.live()
                },
            );
            Self::SendLn(this, t_1.live());
        }
    }

    /// Sends the given message and a newline to the socket.
    #[inline]
    pub unsafe fn SendLn(this: *mut Self, message: *const basic_string<i8>) {
        StreamingListener_AbstractSocketWriter::SendLn((*this).socket_writer_.op_arrow(), message);
    }

    /// Called at the start of streaming to notify the receiver what
    /// protocol we are using.
    #[inline]
    pub unsafe fn Start(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                c"gtest_streaming_protocol_version=1.0".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::SendLn(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn FormatBool(ret: *mut basic_string<i8>, this: *mut Self, value: bool) {
        <basic_string<i8>>::ctor_0(
            ret,
            if value { c"1".as_ptr() as *const [i8; 2] } else { c"0".as_ptr() as *const [i8; 2] } as *const i8,
            rt::zeroed!(allocator<i8>),
        );
    }
}
