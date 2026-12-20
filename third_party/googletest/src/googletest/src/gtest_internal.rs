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

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::core_::builder::Call;
use crate::imports::{__errno_location, close, strtoull, write};
use crate::lib::algorithm;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{
    UniquePtrAbstractSocketWriter, UniquePtrDeathTestFactory, UniquePtrInternalRunDeathTestFlag, allocator,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::string::{add_move_move, add_move_str, add_str_move, add_str_string, basic_string, eq_str};
use crate::lib::unordered_map::UnorderedMapTestSuite;
use crate::lib::utility::swap_ref;
use crate::lib::vector::{
    VectorEnvironment, VectorI32Allocator, VectorTestPartResult, VectorTestSuite, VectorTraceInfo, vector,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EmptyTestEventListener, Environment, EnvironmentVtable, TestEventListener, TestEventListenerVtable,
    TestEventListeners, TestInfo, TestProperty, TestResult, TestSuite, TestSuiteVtable, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::streamable_to_string;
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
    DefaultValueHolderFactory, GTestLog, GTestLogSeverity, Mutex, ThreadLocal, is_digit,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS, FLAGS_GTEST_BREAK_ON_FAILURE, FLAGS_GTEST_BRIEF, FLAGS_GTEST_CATCH_EXCEPTIONS,
    FLAGS_GTEST_COLOR, FLAGS_GTEST_FAIL_FAST, FLAGS_GTEST_FILTER, FLAGS_GTEST_LIST_TESTS, FLAGS_GTEST_OUTPUT,
    FLAGS_GTEST_PRINT_TIME, FLAGS_GTEST_PRINT_UTF8, FLAGS_GTEST_RANDOM_SEED,
    FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING, FLAGS_GTEST_REPEAT, FLAGS_GTEST_SHUFFLE,
    FLAGS_GTEST_STACK_TRACE_DEPTH, FLAGS_GTEST_STREAM_RESULT_TO, FLAGS_GTEST_THROW_ON_FAILURE, get_time_in_millis,
    is_true,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    FLAGS_GTEST_DEATH_TEST_STYLE, FLAGS_GTEST_DEATH_TEST_USE_FORK, FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST,
    parse_internal_run_death_test_flag,
};

/// A valid random seed must be in [1, MAX_RANDOM_SEED].
pub const MAX_RANDOM_SEED: i32 = 99999;

/// Returns a random seed in range [1, MAX_RANDOM_SEED] based on the
/// given --gtest_random_seed flag value.
#[inline]
pub unsafe fn get_random_seed_from_flag(random_seed_flag: i32) -> i32 {
    let raw_seed: u32 = if random_seed_flag == 0 { get_time_in_millis() as u32 } else { random_seed_flag as u32 };
    // Normalizes the actual seed to range [1, MAX_RANDOM_SEED] such that
    // it's easy to type.
    let normalized_seed = (raw_seed.wrapping_sub(1) % MAX_RANDOM_SEED as u32) as i32 + 1;
    normalized_seed
}

/// Returns the first valid random seed after 'seed'.  The behavior is
/// undefined if 'seed' is invalid.  The seed after MAX_RANDOM_SEED is
/// considered to be 1.
#[inline]
pub unsafe fn get_next_random_seed(seed: i32) -> i32 {
    if !is_true(1 <= seed && seed <= MAX_RANDOM_SEED) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                132,
            );
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                print_str(
                                    GTestLog::get_stream(t.live()),
                                    c"Condition 1 <= seed && seed <= kMaxRandomSeed failed. ".as_ptr(),
                                ),
                                c"Invalid random seed ".as_ptr(),
                            ),
                            seed,
                        ),
                        c" - must be in [1, ".as_ptr(),
                    ),
                    MAX_RANDOM_SEED,
                ),
                c"].".as_ptr(),
            );
        }
    }
    let next_seed = seed.wrapping_add(1);
    if next_seed > MAX_RANDOM_SEED { 1 } else { next_seed }
}

/// This class saves the values of all Google Test flags in its c'tor, and
/// restores them in its d'tor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTestFlagSaver {
    /// Fields for saving the original values of flags.
    pub also_run_disabled_tests: bool,
    pub break_on_failure: bool,
    pub catch_exceptions: bool,
    pub color: basic_string<i8>,
    pub death_test_style: basic_string<i8>,
    pub death_test_use_fork: bool,
    pub fail_fast: bool,
    pub filter: basic_string<i8>,
    pub internal_run_death_test: basic_string<i8>,
    pub list_tests: bool,
    pub output: basic_string<i8>,
    pub brief: bool,
    pub print_time: bool,
    pub print_utf8: bool,
    pub random_seed: i32,
    pub repeat: i32,
    pub recreate_environments_when_repeating: bool,
    pub shuffle: bool,
    pub stack_trace_depth: i32,
    pub stream_result_to: basic_string<i8>,
    pub throw_on_failure: bool,
}

impl GTestFlagSaver {
    /// The c'tor.
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).color);
        <basic_string<i8>>::construct(&raw mut (*this).death_test_style);
        <basic_string<i8>>::construct(&raw mut (*this).filter);
        <basic_string<i8>>::construct(&raw mut (*this).internal_run_death_test);
        <basic_string<i8>>::construct(&raw mut (*this).output);
        <basic_string<i8>>::construct(&raw mut (*this).stream_result_to);
        (*this).also_run_disabled_tests = *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p();
        (*this).break_on_failure = *FLAGS_GTEST_BREAK_ON_FAILURE.p();
        (*this).catch_exceptions = *FLAGS_GTEST_CATCH_EXCEPTIONS.p();
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).color, FLAGS_GTEST_COLOR.p());
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).death_test_style, FLAGS_GTEST_DEATH_TEST_STYLE.p());
        (*this).death_test_use_fork = *FLAGS_GTEST_DEATH_TEST_USE_FORK.p();
        (*this).fail_fast = *FLAGS_GTEST_FAIL_FAST.p();
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).filter, FLAGS_GTEST_FILTER.p());
        <basic_string<i8>>::assign_str_str_2(
            &raw mut (*this).internal_run_death_test,
            FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p(),
        );
        (*this).list_tests = *FLAGS_GTEST_LIST_TESTS.p();
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).output, FLAGS_GTEST_OUTPUT.p());
        (*this).brief = *FLAGS_GTEST_BRIEF.p();
        (*this).print_time = *FLAGS_GTEST_PRINT_TIME.p();
        (*this).print_utf8 = *FLAGS_GTEST_PRINT_UTF8.p();
        (*this).random_seed = *FLAGS_GTEST_RANDOM_SEED.p();
        (*this).repeat = *FLAGS_GTEST_REPEAT.p();
        (*this).recreate_environments_when_repeating = *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p();
        (*this).shuffle = *FLAGS_GTEST_SHUFFLE.p();
        (*this).stack_trace_depth = *FLAGS_GTEST_STACK_TRACE_DEPTH.p();
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).stream_result_to, FLAGS_GTEST_STREAM_RESULT_TO.p());
        (*this).throw_on_failure = *FLAGS_GTEST_THROW_ON_FAILURE.p();
    }

    /// The d'tor is not virtual.  DO NOT INHERIT FROM THIS CLASS.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p() = (*this).also_run_disabled_tests;
        *FLAGS_GTEST_BREAK_ON_FAILURE.p() = (*this).break_on_failure;
        *FLAGS_GTEST_CATCH_EXCEPTIONS.p() = (*this).catch_exceptions;
        <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_COLOR.p(), &raw const (*this).color);
        <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_DEATH_TEST_STYLE.p(), &raw const (*this).death_test_style);
        *FLAGS_GTEST_DEATH_TEST_USE_FORK.p() = (*this).death_test_use_fork;
        <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_FILTER.p(), &raw const (*this).filter);
        *FLAGS_GTEST_FAIL_FAST.p() = (*this).fail_fast;
        <basic_string<i8>>::assign_str_str_2(
            FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p(),
            &raw const (*this).internal_run_death_test,
        );
        *FLAGS_GTEST_LIST_TESTS.p() = (*this).list_tests;
        <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_OUTPUT.p(), &raw const (*this).output);
        *FLAGS_GTEST_BRIEF.p() = (*this).brief;
        *FLAGS_GTEST_PRINT_TIME.p() = (*this).print_time;
        *FLAGS_GTEST_PRINT_UTF8.p() = (*this).print_utf8;
        *FLAGS_GTEST_RANDOM_SEED.p() = (*this).random_seed;
        *FLAGS_GTEST_REPEAT.p() = (*this).repeat;
        *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p() = (*this).recreate_environments_when_repeating;
        *FLAGS_GTEST_SHUFFLE.p() = (*this).shuffle;
        *FLAGS_GTEST_STACK_TRACE_DEPTH.p() = (*this).stack_trace_depth;
        <basic_string<i8>>::assign_str_str_2(FLAGS_GTEST_STREAM_RESULT_TO.p(), &raw const (*this).stream_result_to);
        *FLAGS_GTEST_THROW_ON_FAILURE.p() = (*this).throw_on_failure;
        <basic_string<i8>>::destroy(&raw mut (*this).stream_result_to);
        <basic_string<i8>>::destroy(&raw mut (*this).output);
        <basic_string<i8>>::destroy(&raw mut (*this).internal_run_death_test);
        <basic_string<i8>>::destroy(&raw mut (*this).filter);
        <basic_string<i8>>::destroy(&raw mut (*this).death_test_style);
        <basic_string<i8>>::destroy(&raw mut (*this).color);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for GTestFlagSaver {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { GTestFlagSaver::destroy(this) }
}

// STL container utilities.

/// Returns the number of elements in the given container that satisfy
/// the given predicate.
#[inline]
pub unsafe fn count_if<T: Copy>(
    c: *const vector<*mut T, allocator<*mut T>>,
    predicate: Option<unsafe fn(*const T) -> bool>,
) -> i32 {
    // Implemented as an explicit loop since std::count_if() in libCstd on
    // Solaris has a non-standard signature.
    let mut count: i32 = 0;
    let mut it = vector::<*mut T, allocator<*mut T>>::begin_const(c);
    while !eq_wrap_iter_wrap_iter::<*mut T>(it, vector::<*mut T, allocator<*mut T>>::end_const(c)) {
        if rt::known(predicate)(*it.deref()) {
            count = count.wrapping_add(1);
        }
        __wrap_iter::<*const *mut T>::inc(&raw mut it);
    }
    count
}

#[inline]
pub unsafe fn count_if_test_part_result(
    c: *const VectorTestPartResult,
    predicate: Option<unsafe fn(*const TestPartResult) -> bool>,
) -> i32 {
    // Implemented as an explicit loop since std::count_if() in libCstd on
    // Solaris has a non-standard signature.
    let mut count: i32 = 0;
    let mut it = VectorTestPartResult::begin_const(c);
    while !eq_wrap_iter_wrap_iter::<TestPartResult>(it, VectorTestPartResult::end_const(c)) {
        if rt::known(predicate)(it.deref()) {
            count = count.wrapping_add(1);
        }
        __wrap_iter::<*const TestPartResult>::inc(&raw mut it);
    }
    count
}

/// Applies a function/functor to each element in the container.
pub unsafe fn for_each<T: Copy>(c: *const vector<*mut T, allocator<*mut T>>, functor: Option<unsafe fn(*mut T)>) {
    algorithm::for_each::<__wrap_iter<*const *mut T>, Option<unsafe fn(*mut T)>>(
        vector::<*mut T, allocator<*mut T>>::begin_const(c),
        vector::<*mut T, allocator<*mut T>>::end_const(c),
        functor,
    );
}

/// Returns the i-th element of the vector, or default_value if i is not
/// in range [0, v.size()).
#[inline]
pub unsafe fn get_element_or(v: *const VectorI32Allocator, i: i32, default_value: i32) -> i32 {
    if i < 0 || i >= VectorI32Allocator::size(v) as i32 {
        default_value
    } else {
        *VectorI32Allocator::index_const(v, i as usize)
    }
}

/// Performs an in-place shuffle of a range of the vector's elements.
/// 'begin' and 'end' are element indices as an STL-style range;
/// i.e. [begin, end) are shuffled, where 'end' == size() means to
/// shuffle to the end of the vector.
pub unsafe fn shuffle_range(random: *mut Random, begin: i32, end: i32, v: *mut VectorI32Allocator) {
    let size = VectorI32Allocator::size(v) as i32;
    if !is_true(0 <= begin && begin <= size) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                305,
            );
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                print_str(
                                    GTestLog::get_stream(t.live()),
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
    if !is_true(begin <= end && end <= size) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                308,
            );
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(
                                basic_ostream::shl_i32(
                                    print_str(
                                        print_str(
                                            GTestLog::get_stream(t.live()),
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
        let selected = begin.wrapping_add(Random::generate(random, range_width as u32) as i32);
        swap_ref::<i32>(
            VectorI32Allocator::index(v, selected as usize),
            VectorI32Allocator::index(v, last_in_range as usize),
        );
        range_width -= 1;
    }
}

/// Performs an in-place shuffle of the vector's elements.
#[inline]
pub unsafe fn shuffle(random: *mut Random, v: *mut VectorI32Allocator) {
    shuffle_range(random, 0, VectorI32Allocator::size(v) as i32, v);
}

/// A function for deleting an object.  Handy for being used as a
/// functor.
pub unsafe fn delete_environment(x: *mut Environment) {
    if !x.is_null() {
        ((**(x as *const *const EnvironmentVtable)).delete)(x);
    }
}

pub unsafe fn delete_test_event_listener(x: *mut TestEventListener) {
    if !x.is_null() {
        ((**(x as *const *const TestEventListenerVtable)).delete)(x);
    }
}

pub unsafe fn delete_test_info(x: *mut TestInfo) {
    if !x.is_null() {
        TestInfo::destroy(x);
        rt::operator_delete(x as *mut rt::c_void);
    }
}

pub unsafe fn delete_test_suite(x: *mut TestSuite) {
    if !x.is_null() {
        ((**(x as *const *const TestSuiteVtable)).delete)(x);
    }
}

/// A predicate that checks the key of a TestProperty against a known key.
///
/// TestPropertyKeyIs is copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPropertyKeyIs {
    pub key: basic_string<i8>,
}

impl TestPropertyKeyIs {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).key); }

    /// Constructor.
    ///
    /// TestPropertyKeyIs has NO default constructor.
    #[inline]
    pub unsafe fn construct(this: *mut Self, key: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).key, key);
    }

    /// Returns true if and only if the test name of test property matches on key.
    #[inline]
    pub unsafe fn call(this: *const Self, test_property: *const TestProperty) -> bool {
        eq_str(&raw const (*this).key, TestProperty::key(test_property))
    }
}

impl rt::Destroy for TestPropertyKeyIs {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPropertyKeyIs) { TestPropertyKeyIs::destroy(this) }
}

impl Call<TestProperty> for TestPropertyKeyIs {
    #[inline(always)]
    unsafe fn call(this: *const Self, test_property: *const TestProperty) -> bool {
        TestPropertyKeyIs::call(this, test_property)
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
pub struct OsStackTraceGetterInterface {
    pub vptr: *const rt::Table,
}

impl OsStackTraceGetterInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const OS_STACK_TRACE_GETTER_INTERFACE_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetterInterfaceVtable {
    pub destroy: unsafe fn(*mut OsStackTraceGetterInterface),
    pub delete: unsafe fn(*mut OsStackTraceGetterInterface),
    pub current_stack_trace: unsafe fn(*mut basic_string<i8>, *mut OsStackTraceGetterInterface, i32, i32),
    pub upon_leaving_g_test: unsafe fn(*mut OsStackTraceGetterInterface),
}

pub static OS_STACK_TRACE_GETTER_INTERFACE_VTABLE: rt::Const<(rt::VTable<OsStackTraceGetterInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OsStackTraceGetterInterfaceVtable {
            destroy: OsStackTraceGetterInterface::destroy,
            delete: |p0| unsafe {
                OsStackTraceGetterInterface::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            current_stack_trace: |p0, p1, p2, p3| rt::pure_virtual(),
            upon_leaving_g_test: |p0| rt::pure_virtual(),
        },
    },));

/// A working implementation of the OsStackTraceGetterInterface interface.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetter {
    pub base: OsStackTraceGetterInterface,
}

impl OsStackTraceGetter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OsStackTraceGetterInterface::destroy(this as *mut OsStackTraceGetterInterface);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: OsStackTraceGetterInterface::new() };
        this.base.vptr = &raw const OS_STACK_TRACE_GETTER_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetterVtable {
    pub destroy: unsafe fn(*mut OsStackTraceGetter),
    pub delete: unsafe fn(*mut OsStackTraceGetter),
    pub current_stack_trace: unsafe fn(*mut basic_string<i8>, *mut OsStackTraceGetter, i32, i32),
    pub upon_leaving_g_test: unsafe fn(*mut OsStackTraceGetter),
}

pub static OS_STACK_TRACE_GETTER_VTABLE: rt::Const<(rt::VTable<OsStackTraceGetterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OsStackTraceGetterVtable {
            destroy: OsStackTraceGetter::destroy,
            delete: |p0| unsafe {
                OsStackTraceGetter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            current_stack_trace: OsStackTraceGetter::current_stack_trace,
            upon_leaving_g_test: OsStackTraceGetter::upon_leaving_g_test,
        },
    },));

/// Information about a Google Test trace point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInfo {
    pub file: *const i8,
    pub line: i32,
    pub message: basic_string<i8>,
}

impl TraceInfo {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).message); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
        <basic_string<i8>>::construct_copy(&raw mut (*this).message, &raw const (*p1).message);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).file = (*p1).file;
        (*this).line = (*p1).line;
        <basic_string<i8>>::construct_move(&raw mut (*this).message, &raw mut (*p1).message);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }
}

impl ConstructCopy<*const TraceInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for TraceInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TraceInfo::construct_copy(this, p1) }
}

impl ConstructCopy<*mut TraceInfo, 0, (), (), (), (), (), (), (), (), (), (), 0> for TraceInfo {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { TraceInfo::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for TraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TraceInfo::destroy(this) }
}

impl rt::Destroy for TraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceInfo) { TraceInfo::destroy(this) }
}

/// This is the default global test part result reporter used in UnitTestImpl.
/// This class should only be used by UnitTestImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub unit_test: *mut UnitTestImpl,
}

impl DefaultGlobalTestPartResultReporter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestPartResultReporterInterface::destroy(this as *mut TestPartResultReporterInterface);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalTestPartResultReporterVtable {
    pub destroy: unsafe fn(*mut DefaultGlobalTestPartResultReporter),
    pub delete: unsafe fn(*mut DefaultGlobalTestPartResultReporter),
    pub report_test_part_result: unsafe fn(*mut DefaultGlobalTestPartResultReporter, *const TestPartResult),
}

pub static DEFAULT_GLOBAL_TEST_PART_RESULT_REPORTER_VTABLE: rt::Const<(
    rt::VTable<DefaultGlobalTestPartResultReporterVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultGlobalTestPartResultReporterVtable {
        destroy: DefaultGlobalTestPartResultReporter::destroy,
        delete: |p0| unsafe {
            DefaultGlobalTestPartResultReporter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        report_test_part_result: DefaultGlobalTestPartResultReporter::report_test_part_result,
    },
},));

/// This is the default per thread test part result reporter used in
/// UnitTestImpl. This class should only be used by UnitTestImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPerThreadTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub unit_test: *mut UnitTestImpl,
}

impl DefaultPerThreadTestPartResultReporter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestPartResultReporterInterface::destroy(this as *mut TestPartResultReporterInterface);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPerThreadTestPartResultReporterVtable {
    pub destroy: unsafe fn(*mut DefaultPerThreadTestPartResultReporter),
    pub delete: unsafe fn(*mut DefaultPerThreadTestPartResultReporter),
    pub report_test_part_result: unsafe fn(*mut DefaultPerThreadTestPartResultReporter, *const TestPartResult),
}

pub static DEFAULT_PER_THREAD_TEST_PART_RESULT_REPORTER_VTABLE: rt::Const<(
    rt::VTable<DefaultPerThreadTestPartResultReporterVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultPerThreadTestPartResultReporterVtable {
        destroy: DefaultPerThreadTestPartResultReporter::destroy,
        delete: |p0| unsafe {
            DefaultPerThreadTestPartResultReporter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        report_test_part_result: DefaultPerThreadTestPartResultReporter::report_test_part_result,
    },
},));

/// The private implementation of the UnitTest class.  We don't protect
/// the methods under a mutex, as this class is not accessible by a
/// user and the UnitTest class that delegates work to this class does
/// proper locking.
/// class UnitTestImpl
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestImpl {
    pub vptr: *const rt::Table,
    /// The UnitTest object that owns this implementation object.
    pub parent: *mut UnitTest,
    /// The working directory when the first TEST() or TEST_F() was
    /// executed.
    pub original_working_dir: FilePath,
    /// The default test part result reporters.
    pub default_global_test_part_result_reporter: DefaultGlobalTestPartResultReporter,
    pub default_per_thread_test_part_result_reporter: DefaultPerThreadTestPartResultReporter,
    /// Points to (but doesn't own) the global test part result reporter.
    pub global_test_part_result_reporter: *mut TestPartResultReporterInterface,
    /// Protects read and write access to global_test_part_result_reporter.
    pub global_test_part_result_reporter_mutex: Mutex,
    /// Points to (but doesn't own) the per-thread test part result reporter.
    pub per_thread_test_part_result_reporter: ThreadLocal<*mut TestPartResultReporterInterface>,
    /// The vector of environments that need to be set-up/torn-down
    /// before/after the tests are run.
    pub environments: VectorEnvironment,
    /// The vector of TestSuites in their original order.  It owns the
    /// elements in the vector.
    pub test_suites: VectorTestSuite,
    /// The set of TestSuites by name.
    pub test_suites_by_name: UnorderedMapTestSuite,
    /// Provides a level of indirection for the test suite list to allow
    /// easy shuffling and restoring the test suite order.  The i-th
    /// element of this vector is the index of the i-th test suite in the
    /// shuffled order.
    pub test_suite_indices: VectorI32Allocator,
    /// ParameterizedTestRegistry object used to register value-parameterized
    /// tests.
    pub parameterized_test_registry: ParameterizedTestSuiteRegistry,
    pub type_parameterized_test_registry: TypeParameterizedTestSuiteRegistry,
    /// The set holding the name of parameterized
    /// test suites that may go uninstantiated.
    pub ignored_parameterized_test_suites: SetStringString,
    /// Indicates whether register_parameterized_tests() has been called already.
    pub parameterized_tests_registered: bool,
    /// Index of the last death test suite registered.  Initially -1.
    pub last_death_test_suite: i32,
    /// This points to the TestSuite for the currently running test.  It
    /// changes as Google Test goes through one test suite after another.
    /// When no test is running, this is set to NULL and Google Test
    /// stores assertion results in ad_hoc_test_result.  Initially NULL.
    pub current_test_suite: *mut TestSuite,
    /// This points to the TestInfo for the currently running test.  It
    /// changes as Google Test goes through one test after another.  When
    /// no test is running, this is set to NULL and Google Test stores
    /// assertion results in ad_hoc_test_result.  Initially NULL.
    pub current_test_info: *mut TestInfo,
    /// Normally, a user only writes assertions inside a TEST or TEST_F,
    /// or inside a function called by a TEST or TEST_F.  Since Google
    /// Test keeps track of which test is current running, it can
    /// associate such an assertion with the test it belongs to.
    ///
    /// If an assertion is encountered when no TEST or TEST_F is running,
    /// Google Test attributes the assertion result to an imaginary "ad hoc"
    /// test, and records the result in ad_hoc_test_result.
    pub ad_hoc_test_result: TestResult,
    /// The list of event listeners that can be used to track events inside
    /// Google Test.
    pub listeners: TestEventListeners,
    /// The OS stack trace getter.  Will be deleted when the UnitTest
    /// object is destructed.  By default, an OsStackTraceGetter is used,
    /// but the user can set this field to use a custom getter if that is
    /// desired.
    pub os_stack_trace_getter: *mut OsStackTraceGetterInterface,
    /// True if and only if post_flag_parsing_init() has been called.
    pub post_flag_parse_init_performed: bool,
    /// The random number seed used at the beginning of the test run.
    pub random_seed: i32,
    /// Our random number generator.
    pub random: Random,
    /// The time of the test program start, in ms from the start of the
    /// UNIX epoch.
    pub start_timestamp: isize,
    /// How long the test took to run, in milliseconds.
    pub elapsed_time: isize,
    /// The decomposed components of the gtest_internal_run_death_test flag,
    /// parsed when RUN_ALL_TESTS is called.
    pub internal_run_death_test_flag: UniquePtrInternalRunDeathTestFlag,
    pub death_test_factory: UniquePtrDeathTestFactory,
    /// A per-thread stack of traces created by the SCOPED_TRACE() macro.
    pub gtest_trace_stack: ThreadLocal<VectorTraceInfo>,
    /// The value of GTEST_FLAG(catch_exceptions) at the moment run_all_tests()
    /// starts.
    pub catch_exceptions: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReactionToSharding {
    HONOR_SHARDING_PROTOCOL,
    IGNORE_SHARDING_PROTOCOL,
}

impl UnitTestImpl {
    /// Gets the time of the test program start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp }

    /// Gets the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time }

    /// Returns true if and only if the unit test passed (i.e. all test suites
    /// passed).
    #[inline]
    pub unsafe fn passed(this: *const Self) -> bool { !Self::failed(this) }

    /// Returns true if and only if the unit test failed (i.e. some test suite
    /// failed or something outside of all tests failed).
    #[inline]
    pub unsafe fn failed(this: *const Self) -> bool {
        Self::failed_test_suite_count(this) > 0 || TestResult::failed(Self::ad_hoc_test_result(this))
    }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    #[inline]
    pub unsafe fn get_test_suite(this: *const Self, i: i32) -> *const TestSuite {
        let index = get_element_or(&raw const (*this).test_suite_indices, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestSuite>()
        } else {
            *VectorTestSuite::index_const(&raw const (*this).test_suites, index as usize)
        }
    }

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn get_test_case(this: *const Self, i: i32) -> *const TestSuite { Self::get_test_suite(this, i) }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    #[inline]
    pub unsafe fn get_mutable_suite_case(this: *mut Self, i: i32) -> *mut TestSuite {
        let index = get_element_or(&raw const (*this).test_suite_indices, i, -1);
        if index < 0 {
            std::ptr::null_mut::<TestSuite>()
        } else {
            *VectorTestSuite::index(&raw mut (*this).test_suites, index as usize)
        }
    }

    /// Provides access to the event listener list.
    #[inline]
    pub unsafe fn listeners(this: *mut Self) -> *mut TestEventListeners { &raw mut (*this).listeners }

    /// Returns the TestResult for the ad hoc test.
    #[inline]
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult { &raw const (*this).ad_hoc_test_result }

    /// Adds a TestInfo to the unit test.
    ///
    /// Arguments:
    ///
    ///   set_up_tc:    pointer to the function that sets up the test suite
    ///   tear_down_tc: pointer to the function that tears down the test suite
    ///   test_info:    the TestInfo object
    #[inline]
    pub unsafe fn add_test_info(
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
        // add_test_info(), which is called to register a TEST or TEST_F
        // before main() is reached.
        if FilePath::is_empty(&raw const (*this).original_working_dir) {
            {
                rt::temp!(t, FilePath);
                FilePath::get_current_dir(t.p());
                FilePath::assign_move(&raw mut (*this).original_working_dir, t.live());
            }
            if !is_true(!FilePath::is_empty(&raw const (*this).original_working_dir)) {
                {
                    rt::temp!(t, GTestLog);
                    GTestLog::construct(
                        t.p(),
                        GTestLogSeverity::GTEST_FATAL,
                        c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                        685,
                    );
                    print_str(
                        print_str(
                            GTestLog::get_stream(t.live()),
                            c"Condition !original_working_dir_.IsEmpty() failed. ".as_ptr(),
                        ),
                        c"Failed to get the current working directory.".as_ptr(),
                    );
                }
            }
        }
        TestSuite::add_test_info(
            Self::get_test_suite_string(
                this,
                &raw const (*test_info).test_suite_name,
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
        &raw mut (*this).parameterized_test_registry
    }

    #[inline]
    pub unsafe fn ignored_parameterized_test_suites(this: *mut Self) -> *mut SetStringString {
        &raw mut (*this).ignored_parameterized_test_suites
    }

    /// Returns TypeParameterizedTestSuiteRegistry object used to keep track of
    /// type-parameterized tests and instantiations of them.
    #[inline]
    pub unsafe fn type_parameterized_test_registry(this: *mut Self) -> *mut TypeParameterizedTestSuiteRegistry {
        &raw mut (*this).type_parameterized_test_registry
    }

    /// Clears the results of all tests, except the ad hoc tests.
    #[inline]
    pub unsafe fn clear_non_ad_hoc_test_result(this: *mut Self) {
        for_each::<TestSuite>(&raw const (*this).test_suites, Some(TestSuite::clear_test_suite_result));
    }

    #[inline]
    pub unsafe fn current_test_suite(this: *const Self) -> *const TestSuite { (*this).current_test_suite }

    #[inline]
    pub unsafe fn current_test_info(this: *mut Self) -> *mut TestInfo { (*this).current_test_info }

    #[inline]
    pub unsafe fn current_test_info_const(this: *const Self) -> *const TestInfo { (*this).current_test_info }

    /// Returns the vector of environments that need to be set-up/torn-down
    /// before/after the tests are run.
    #[inline]
    pub unsafe fn environments(this: *mut Self) -> *mut VectorEnvironment { &raw mut (*this).environments }

    /// Getters for the per-thread Google Test trace stack.
    #[inline]
    pub unsafe fn gtest_trace_stack(this: *mut Self) -> *mut VectorTraceInfo {
        ThreadLocal::<VectorTraceInfo>::pointer::<DefaultValueHolderFactory<VectorTraceInfo>>(
            &raw mut (*this).gtest_trace_stack,
        )
    }

    #[inline]
    pub unsafe fn init_death_test_subprocess_control_info(this: *mut Self) {
        UniquePtrInternalRunDeathTestFlag::reset::<()>(
            &raw mut (*this).internal_run_death_test_flag,
            parse_internal_run_death_test_flag(),
        );
    }

    /// Returns a pointer to the parsed --gtest_internal_run_death_test
    /// flag, or NULL if that flag was not specified.
    /// This information is useful only in a death test child process.
    /// Must not be called before a call to InitGoogleTest.
    #[inline]
    pub unsafe fn internal_run_death_test_flag(this: *const Self) -> *const InternalRunDeathTestFlag {
        (*this).internal_run_death_test_flag.get()
    }

    /// Returns a pointer to the current death test factory.
    #[inline]
    pub unsafe fn death_test_factory(this: *mut Self) -> *mut DeathTestFactory { (*this).death_test_factory.get() }

    /// Gets the random seed used at the start of the current test iteration.
    #[inline]
    pub unsafe fn random_seed(this: *const Self) -> i32 { (*this).random_seed }

    /// Gets the random number generator.
    #[inline]
    pub unsafe fn random(this: *mut Self) -> *mut Random { &raw mut (*this).random }

    /// Returns the value of GTEST_FLAG(catch_exceptions) at the moment
    /// UnitTest::Run() starts.
    #[inline]
    pub unsafe fn catch_exceptions(this: *const Self) -> bool { (*this).catch_exceptions }

    /// Used by UnitTest::Run() to capture the state of
    /// GTEST_FLAG(catch_exceptions) at the moment it starts.
    #[inline]
    pub unsafe fn set_catch_exceptions(this: *mut Self, value: bool) { (*this).catch_exceptions = value; }

    /// Sets the TestSuite object for the test that's currently running.
    #[inline]
    pub unsafe fn set_current_test_suite(this: *mut Self, a_current_test_suite: *mut TestSuite) {
        (*this).current_test_suite = a_current_test_suite;
    }

    /// Sets the TestInfo object for the test that's currently running.  If
    /// current_test_info is NULL, the assertion results will be stored in
    /// ad_hoc_test_result.
    #[inline]
    pub unsafe fn set_current_test_info(this: *mut Self, a_current_test_info: *mut TestInfo) {
        (*this).current_test_info = a_current_test_info;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTestImplVtable {
    pub destroy: unsafe fn(*mut UnitTestImpl),
    pub delete: unsafe fn(*mut UnitTestImpl),
}

pub static UNIT_TEST_IMPL_VTABLE: rt::Const<(rt::VTable<UnitTestImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnitTestImplVtable {
        destroy: UnitTestImpl::destroy,
        delete: |p0| unsafe {
            UnitTestImpl::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

/// Convenience function for accessing the global UnitTest
/// implementation object.
#[inline]
pub unsafe fn get_unit_test_impl() -> *mut UnitTestImpl { UnitTest::impl_(UnitTest::get_instance()) }

/// Attempts to parse a string into a positive integer pointed to by the
/// number parameter.  Returns true if that is possible.
/// GTEST_HAS_DEATH_TEST implies that we have ::std::string, so we can use
/// it here.
pub unsafe fn parse_natural_number(str_: *const basic_string<i8>, number: *mut i32) -> bool {
    // Fail fast if the given string does not begin with a digit;
    // this bypasses strtoXXX's "optional leading whitespace and plus
    // or minus sign" semantics, which are undesirable here.
    if <basic_string<i8>>::empty(str_) || !is_digit(*<basic_string<i8>>::index(str_, 0)) {
        return false;
    }
    *__errno_location() = 0;
    let mut end = std::ptr::null_mut::<i8>();
    // BiggestConvertible is the largest integer type that system-provided
    // string-to-number conversion routines can return.
    let parsed = strtoull(<basic_string<i8>>::c_str(str_), &raw mut end, 10); // NOLINT
    let parse_success = *end == 0 && *__errno_location() == 0;
    if !is_true(size_of::<i32>() <= size_of::<u64>()) {
        {
            rt::temp!(t, GTestLog);
            GTestLog::construct(
                t.p(),
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                1018,
            );
            print_str(GTestLog::get_stream(t.live()), c"Condition sizeof(Integer) <= sizeof(parsed) failed. ".as_ptr());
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
    pub socket_writer: UniquePtrAbstractSocketWriter,
}

impl StreamingListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const STREAMING_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrAbstractSocketWriter::destroy::<(), (), ()>(&raw mut (*this).socket_writer);
        EmptyTestEventListener::destroy(this as *mut EmptyTestEventListener);
    }
}

/// Abstract base class for writing strings to a socket.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractSocketWriter {
    pub vptr: *const rt::Table,
}

impl AbstractSocketWriter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Closes the socket.
    #[inline]
    pub unsafe fn close_connection(this: *mut Self) {}

    /// Sends a string and a newline to the socket.
    #[inline]
    pub unsafe fn send_ln(this: *mut Self, message: *const basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            SocketWriter::send(this as *mut SocketWriter, {
                add_str_string(t.p(), message, c"\n".as_ptr());
                t.live()
            });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractSocketWriterVtable {
    pub destroy: unsafe fn(*mut AbstractSocketWriter),
    pub delete: unsafe fn(*mut AbstractSocketWriter),
    pub send: unsafe fn(*mut AbstractSocketWriter, *const basic_string<i8>),
    pub close_connection: unsafe fn(*mut AbstractSocketWriter),
}

/// Concrete class for actually writing strings to a socket.
/// class SocketWriter
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SocketWriter {
    pub base: AbstractSocketWriter,
    /// socket file descriptor
    pub sockfd: i32,
    pub host_name: basic_string<i8>,
    pub port_num: basic_string<i8>,
}

impl SocketWriter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, host: *const basic_string<i8>, port: *const basic_string<i8>) {
        *(this as *mut AbstractSocketWriter) = AbstractSocketWriter::new();
        (*this).base.vptr = &raw const SOCKET_WRITER_VTABLE.0.0.slots as *const rt::Table;
        (*this).sockfd = -1;
        <basic_string<i8>>::construct_copy(&raw mut (*this).host_name, host);
        <basic_string<i8>>::construct_copy(&raw mut (*this).port_num, port);
        Self::make_connection(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const SOCKET_WRITER_VTABLE.0.0.slots as *const rt::Table;
        if (*this).sockfd != -1 {
            Self::close_connection(this);
        }
        <basic_string<i8>>::destroy(&raw mut (*this).port_num);
        <basic_string<i8>>::destroy(&raw mut (*this).host_name);
        AbstractSocketWriter::destroy(this as *mut AbstractSocketWriter);
    }

    /// Sends a string to the socket.
    #[inline]
    pub unsafe fn send(this: *mut Self, message: *const basic_string<i8>) {
        if !is_true((*this).sockfd != -1) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                    1087,
                );
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"Condition sockfd_ != -1 failed. ".as_ptr()),
                    c"Send() can be called only when there is a connection.".as_ptr(),
                );
            }
        }
        let len = <basic_string<i8>>::length(message);
        if write((*this).sockfd, <basic_string<i8>>::c_str(message) as *const rt::c_void, len) != len as isize {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_WARNING,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                    1092,
                );
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                GTestLog::get_stream(t.live()),
                                c"stream_result_to: failed to stream to ".as_ptr(),
                            ),
                            &raw const (*this).host_name,
                        ),
                        c":".as_ptr(),
                    ),
                    &raw const (*this).port_num,
                );
            }
        }
    }

    /// Closes the socket.
    #[inline]
    pub unsafe fn close_connection(this: *mut Self) {
        if !is_true((*this).sockfd != -1) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".as_ptr(),
                    1103,
                );
                print_str(
                    print_str(GTestLog::get_stream(t.live()), c"Condition sockfd_ != -1 failed. ".as_ptr()),
                    c"CloseConnection() can be called only when there is a connection.".as_ptr(),
                );
            }
        }
        close((*this).sockfd);
        (*this).sockfd = -1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SocketWriterVtable {
    pub destroy: unsafe fn(*mut SocketWriter),
    pub delete: unsafe fn(*mut SocketWriter),
    pub send: unsafe fn(*mut SocketWriter, *const basic_string<i8>),
    pub close_connection: unsafe fn(*mut SocketWriter),
}

impl AbstractSocketWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const ABSTRACT_SOCKET_WRITER_VTABLE.0.0.slots as *const rt::Table }
    }
}

pub static ABSTRACT_SOCKET_WRITER_VTABLE: rt::Const<(rt::VTable<AbstractSocketWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AbstractSocketWriterVtable {
            destroy: AbstractSocketWriter::destroy,
            delete: |p0| unsafe {
                AbstractSocketWriter::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            send: |p0, p1| rt::pure_virtual(),
            close_connection: AbstractSocketWriter::close_connection,
        },
    },));

pub static SOCKET_WRITER_VTABLE: rt::Const<(rt::VTable<SocketWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SocketWriterVtable {
        destroy: SocketWriter::destroy,
        delete: |p0| unsafe {
            SocketWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send: SocketWriter::send,
        close_connection: SocketWriter::close_connection,
    },
},));

impl StreamingListener {
    #[inline]
    pub unsafe fn new(host: *const basic_string<i8>, port: *const basic_string<i8>) -> Self {
        let mut this = Self {
            base: EmptyTestEventListener::new(),
            socket_writer: UniquePtrAbstractSocketWriter::with_p({
                let p = rt::operator_new(size_of::<SocketWriter>()) as *mut SocketWriter;
                SocketWriter::construct(p, host, port);
                p
            } as *mut AbstractSocketWriter),
        };
        this.base.base.vptr = &raw const STREAMING_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        Self::start(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn on_test_program_start(this: *mut Self, p1: *const UnitTest) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"event=TestProgramStart".as_ptr(), rt::zeroed!(allocator<i8>));
            Self::send_ln(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn on_test_program_end(this: *mut Self, unit_test: *const UnitTest) {
        // Note that Google Test current only report elapsed time for each
        // test iteration, not for the entire test program.
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"event=TestProgramEnd&passed=".as_ptr(), {
                Self::format_bool(t.p(), this, UnitTest::passed(unit_test));
                t.live()
            });
            Self::send_ln(this, t_2.live());
        }
        // Notify the streaming server to stop.
        let object = (*this).socket_writer.arrow();
        ((**(object as *const *const AbstractSocketWriterVtable)).close_connection)(object);
    }

    #[inline]
    pub unsafe fn on_test_iteration_start(this: *mut Self, p1: *const UnitTest, iteration: i32) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_str_move(t_2.p(), c"event=TestIterationStart&iteration=".as_ptr(), {
                streamable_to_string::<i32>(t.p(), &raw const iteration);
                t.live()
            });
            Self::send_ln(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn on_test_iteration_end(this: *mut Self, unit_test: *const UnitTest, p2: i32) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_5 = rt::room!(isize);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            add_move_str(
                t_7.p(),
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_4.p(), c"event=TestIterationEnd&passed=".as_ptr(), {
                                        Self::format_bool(t.p(), this, UnitTest::passed(unit_test));
                                        t.live()
                                    });
                                    t_4.live()
                                },
                                c"&elapsed_time=".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            streamable_to_string::<isize>(t_6.p(), {
                                t_5 = UnitTest::elapsed_time(unit_test);
                                &raw const t_5
                            });
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"ms".as_ptr(),
            );
            Self::send_ln(this, t_7.live());
        }
    }

    /// Note that "event=TestCaseStart" is a wire format and has to remain
    /// "case" for compatibility
    #[inline]
    pub unsafe fn on_test_suite_start(this: *mut Self, test_suite: *const TestSuite) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"event=TestCaseStart&name=".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                TestSuite::name(test_suite),
            );
            Self::send_ln(this, t_2.live());
        }
    }

    /// Note that "event=TestCaseEnd" is a wire format and has to remain
    /// "case" for compatibility
    #[inline]
    pub unsafe fn on_test_suite_end(this: *mut Self, test_suite: *const TestSuite) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_5 = rt::room!(isize);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            add_move_str(
                t_7.p(),
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_4.p(), c"event=TestCaseEnd&passed=".as_ptr(), {
                                        Self::format_bool(t.p(), this, TestSuite::passed(test_suite));
                                        t.live()
                                    });
                                    t_4.live()
                                },
                                c"&elapsed_time=".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            streamable_to_string::<isize>(t_6.p(), {
                                t_5 = TestSuite::elapsed_time(test_suite);
                                &raw const t_5
                            });
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"ms".as_ptr(),
            );
            Self::send_ln(this, t_7.live());
        }
    }

    #[inline]
    pub unsafe fn on_test_start(this: *mut Self, test_info: *const TestInfo) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_str(
                t_2.p(),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"event=TestStart&name=".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                TestInfo::name(test_info),
            );
            Self::send_ln(this, t_2.live());
        }
    }

    #[inline]
    pub unsafe fn on_test_end(this: *mut Self, test_info: *const TestInfo) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_5 = rt::room!(isize);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            add_move_str(
                t_7.p(),
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_4.p(), c"event=TestEnd&passed=".as_ptr(), {
                                        Self::format_bool(t.p(), this, TestResult::passed(TestInfo::result(test_info)));
                                        t.live()
                                    });
                                    t_4.live()
                                },
                                c"&elapsed_time=".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            streamable_to_string::<isize>(t_6.p(), {
                                t_5 = TestResult::elapsed_time(TestInfo::result(test_info));
                                &raw const t_5
                            });
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"ms".as_ptr(),
            );
            Self::send_ln(this, t_7.live());
        }
    }

    #[inline]
    pub unsafe fn on_test_part_result(this: *mut Self, test_part_result: *const TestPartResult) {
        let mut file_name = TestPartResult::file_name(test_part_result);
        if file_name.is_null() {
            file_name = rt::EMPTY.as_ptr();
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_6 = rt::room!(i32);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            add_move_move(
                t_9.p(),
                {
                    add_move_str(
                        t_2.p(),
                        {
                            add_move_move(
                                t_3.p(),
                                {
                                    add_move_str(
                                        t_4.p(),
                                        {
                                            add_str_move(t_5.p(), c"event=TestPartResult&file=".as_ptr(), {
                                                Self::url_encode(t.p(), file_name);
                                                t.live()
                                            });
                                            t_5.live()
                                        },
                                        c"&line=".as_ptr(),
                                    );
                                    t_4.live()
                                },
                                {
                                    streamable_to_string::<i32>(t_7.p(), {
                                        t_6 = TestPartResult::line_number(test_part_result);
                                        &raw const t_6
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
                    Self::url_encode(t_8.p(), TestPartResult::message(test_part_result));
                    t_8.live()
                },
            );
            Self::send_ln(this, t_9.live());
        }
    }

    /// Sends the given message and a newline to the socket.
    #[inline]
    pub unsafe fn send_ln(this: *mut Self, message: *const basic_string<i8>) {
        AbstractSocketWriter::send_ln((*this).socket_writer.arrow(), message);
    }

    /// Called at the start of streaming to notify the receiver what
    /// protocol we are using.
    #[inline]
    pub unsafe fn start(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                c"gtest_streaming_protocol_version=1.0".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            Self::send_ln(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn format_bool(ret: *mut basic_string<i8>, this: *mut Self, value: bool) {
        <basic_string<i8>>::construct_with_s(
            ret,
            if value { rt::literal(b"1\0") } else { rt::literal(b"0\0") } as *const i8,
            rt::zeroed!(allocator<i8>),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StreamingListenerVtable {
    pub destroy: unsafe fn(*mut StreamingListener),
    pub delete: unsafe fn(*mut StreamingListener),
    pub on_test_program_start: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub on_test_iteration_start: unsafe fn(*mut StreamingListener, *const UnitTest, i32),
    pub on_environments_set_up_start: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub on_environments_set_up_end: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub on_test_suite_start: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub on_test_case_start: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub on_test_start: unsafe fn(*mut StreamingListener, *const TestInfo),
    pub on_test_disabled: unsafe fn(*mut StreamingListener, *const TestInfo),
    pub on_test_part_result: unsafe fn(*mut StreamingListener, *const TestPartResult),
    pub on_test_end: unsafe fn(*mut StreamingListener, *const TestInfo),
    pub on_test_suite_end: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub on_test_case_end: unsafe fn(*mut StreamingListener, *const TestSuite),
    pub on_environments_tear_down_start: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub on_environments_tear_down_end: unsafe fn(*mut StreamingListener, *const UnitTest),
    pub on_test_iteration_end: unsafe fn(*mut StreamingListener, *const UnitTest, i32),
    pub on_test_program_end: unsafe fn(*mut StreamingListener, *const UnitTest),
}

pub static STREAMING_LISTENER_VTABLE: rt::Const<(rt::VTable<StreamingListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StreamingListenerVtable {
            destroy: StreamingListener::destroy,
            delete: |p0| unsafe {
                StreamingListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_test_program_start: StreamingListener::on_test_program_start,
            on_test_iteration_start: StreamingListener::on_test_iteration_start,
            on_environments_set_up_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_set_up_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_set_up_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_set_up_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_suite_start: StreamingListener::on_test_suite_start,
            on_test_case_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_case_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_start: StreamingListener::on_test_start,
            on_test_disabled: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_disabled(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_part_result: StreamingListener::on_test_part_result,
            on_test_end: StreamingListener::on_test_end,
            on_test_suite_end: StreamingListener::on_test_suite_end,
            on_test_case_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_test_case_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_tear_down_start: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_tear_down_start(p0 as *mut EmptyTestEventListener, p1)
            },
            on_environments_tear_down_end: |p0, p1| unsafe {
                EmptyTestEventListener::on_environments_tear_down_end(p0 as *mut EmptyTestEventListener, p1)
            },
            on_test_iteration_end: StreamingListener::on_test_iteration_end,
            on_test_program_end: StreamingListener::on_test_program_end,
        },
    },));
