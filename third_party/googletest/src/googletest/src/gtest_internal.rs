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

use std::ptr;
use crate::imports::{__errno_location, close, strtoull, write};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::for_each_ptr;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::set::SetStringString;
use crate::lib::string::{add_str, add_string, add_string_copy, add_string_string, eq_str, string};
use crate::lib::unordered_map::UnorderedMapTestSuite;
use crate::lib::utility::swap_mut;
use crate::lib::vector::vector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    EmptyTestEventListener, Environment, TestEventListener, TestEventListeners, TestInfo, TestProperty, TestResult,
    TestSuite, UnitTest,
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
    DefaultValueHolderFactory, GTestLog, GTestLogSeverity, Mutex, ThreadLocal, gtest_check_, is_digit,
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
use rt::{Place as _, Ptr, Text as _};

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
        rt::object!(
            t = GTestLog::construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                132
            )
        );
        print_str(
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition 1 <= seed && seed <= kMaxRandomSeed failed. ".p()),
                    c"Invalid random seed ".p(),
                )
                .shl_i32(seed),
                c" - must be in [1, ".p(),
            )
            .shl_i32(MAX_RANDOM_SEED),
            c"].".p(),
        );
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
    pub color: string,
    pub death_test_style: string,
    pub death_test_use_fork: bool,
    pub fail_fast: bool,
    pub filter: string,
    pub internal_run_death_test: string,
    pub list_tests: bool,
    pub output: string,
    pub brief: bool,
    pub print_time: bool,
    pub print_utf8: bool,
    pub random_seed: i32,
    pub repeat: i32,
    pub recreate_environments_when_repeating: bool,
    pub shuffle: bool,
    pub stack_trace_depth: i32,
    pub stream_result_to: string,
    pub throw_on_failure: bool,
}

impl GTestFlagSaver {
    /// The c'tor.
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().color = string::new();
        self.m().death_test_style = string::new();
        self.m().filter = string::new();
        self.m().internal_run_death_test = string::new();
        self.m().output = string::new();
        self.m().stream_result_to = string::new();
        self.m().also_run_disabled_tests = *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p();
        self.m().break_on_failure = *FLAGS_GTEST_BREAK_ON_FAILURE.p();
        self.m().catch_exceptions = *FLAGS_GTEST_CATCH_EXCEPTIONS.p();
        self.color.assign_str_str_2(FLAGS_GTEST_COLOR.p());
        self.death_test_style.assign_str_str_2(FLAGS_GTEST_DEATH_TEST_STYLE.p());
        self.m().death_test_use_fork = *FLAGS_GTEST_DEATH_TEST_USE_FORK.p();
        self.m().fail_fast = *FLAGS_GTEST_FAIL_FAST.p();
        self.filter.assign_str_str_2(FLAGS_GTEST_FILTER.p());
        self.internal_run_death_test.assign_str_str_2(FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p());
        self.m().list_tests = *FLAGS_GTEST_LIST_TESTS.p();
        self.output.assign_str_str_2(FLAGS_GTEST_OUTPUT.p());
        self.m().brief = *FLAGS_GTEST_BRIEF.p();
        self.m().print_time = *FLAGS_GTEST_PRINT_TIME.p();
        self.m().print_utf8 = *FLAGS_GTEST_PRINT_UTF8.p();
        self.m().random_seed = *FLAGS_GTEST_RANDOM_SEED.p();
        self.m().repeat = *FLAGS_GTEST_REPEAT.p();
        self.m().recreate_environments_when_repeating = *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p();
        self.m().shuffle = *FLAGS_GTEST_SHUFFLE.p();
        self.m().stack_trace_depth = *FLAGS_GTEST_STACK_TRACE_DEPTH.p();
        self.stream_result_to.assign_str_str_2(FLAGS_GTEST_STREAM_RESULT_TO.p());
        self.m().throw_on_failure = *FLAGS_GTEST_THROW_ON_FAILURE.p();
    }

    /// The d'tor is not virtual.  DO NOT INHERIT FROM THIS CLASS.
    #[inline]
    pub unsafe fn destroy(&self) {
        *FLAGS_GTEST_ALSO_RUN_DISABLED_TESTS.p().m() = self.also_run_disabled_tests;
        *FLAGS_GTEST_BREAK_ON_FAILURE.p().m() = self.break_on_failure;
        *FLAGS_GTEST_CATCH_EXCEPTIONS.p().m() = self.catch_exceptions;
        FLAGS_GTEST_COLOR.p().assign_str_str_2(self.color.p());
        FLAGS_GTEST_DEATH_TEST_STYLE.p().assign_str_str_2(self.death_test_style.p());
        *FLAGS_GTEST_DEATH_TEST_USE_FORK.p().m() = self.death_test_use_fork;
        FLAGS_GTEST_FILTER.p().assign_str_str_2(self.filter.p());
        *FLAGS_GTEST_FAIL_FAST.p().m() = self.fail_fast;
        FLAGS_GTEST_INTERNAL_RUN_DEATH_TEST.p().assign_str_str_2(self.internal_run_death_test.p());
        *FLAGS_GTEST_LIST_TESTS.p().m() = self.list_tests;
        FLAGS_GTEST_OUTPUT.p().assign_str_str_2(self.output.p());
        *FLAGS_GTEST_BRIEF.p().m() = self.brief;
        *FLAGS_GTEST_PRINT_TIME.p().m() = self.print_time;
        *FLAGS_GTEST_PRINT_UTF8.p().m() = self.print_utf8;
        *FLAGS_GTEST_RANDOM_SEED.p().m() = self.random_seed;
        *FLAGS_GTEST_REPEAT.p().m() = self.repeat;
        *FLAGS_GTEST_RECREATE_ENVIRONMENTS_WHEN_REPEATING.p().m() = self.recreate_environments_when_repeating;
        *FLAGS_GTEST_SHUFFLE.p().m() = self.shuffle;
        *FLAGS_GTEST_STACK_TRACE_DEPTH.p().m() = self.stack_trace_depth;
        FLAGS_GTEST_STREAM_RESULT_TO.p().assign_str_str_2(self.stream_result_to.p());
        *FLAGS_GTEST_THROW_ON_FAILURE.p().m() = self.throw_on_failure;
        self.stream_result_to.destroy();
        self.output.destroy();
        self.internal_run_death_test.destroy();
        self.filter.destroy();
        self.death_test_style.destroy();
        self.color.destroy();
    }
}

// STL container utilities.

/// Returns the number of elements in the given container that satisfy
/// the given predicate.
#[inline]
pub unsafe fn count_if<T: Copy>(
    c: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
    predicate: Option<unsafe fn(*const T) -> bool>,
) -> i32 {
    // Implemented as an explicit loop since std::count_if() in libCstd on
    // Solaris has a non-standard signature.
    let mut count: i32 = 0;
    let it = c.begin();
    while !eq_wrap_iter(it, c.end()) {
        if rt::known(predicate)((*it.deref()).raw()) {
            count = count.wrapping_add(1);
        }
        it.inc();
    }
    count
}

#[inline]
pub unsafe fn count_if_test_part_result(
    c: Ptr<vector<TestPartResult, allocator<TestPartResult>>>,
    predicate: Option<unsafe fn(*const TestPartResult) -> bool>,
) -> i32 {
    // Implemented as an explicit loop since std::count_if() in libCstd on
    // Solaris has a non-standard signature.
    let mut count: i32 = 0;
    let it = c.begin();
    while !eq_wrap_iter(it, c.end()) {
        if rt::known(predicate)(it.deref().raw()) {
            count = count.wrapping_add(1);
        }
        it.inc();
    }
    count
}

/// Applies a function/functor to each element in the container.
pub unsafe fn for_each<T: Copy>(c: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>, functor: Option<unsafe fn(*mut T)>) {
    for_each_ptr(c.begin(), c.end(), functor);
}

/// Returns the i-th element of the vector, or default_value if i is not
/// in range [0, v.size()).
#[inline]
pub unsafe fn get_element_or(v: Ptr<vector<i32, allocator<i32>>>, i: i32, default_value: i32) -> i32 {
    if i < 0 || i >= v.size() as i32 { default_value } else { *v.index(i as usize) }
}

/// Performs an in-place shuffle of a range of the vector's elements.
/// 'begin' and 'end' are element indices as an STL-style range;
/// i.e. [begin, end) are shuffled, where 'end' == size() means to
/// shuffle to the end of the vector.
pub unsafe fn shuffle_range(random: Ptr<Random>, begin: i32, end: i32, v: Ptr<vector<i32, allocator<i32>>>) {
    let size = v.size() as i32;
    if !is_true(0 <= begin && begin <= size) {
        rt::object!(
            t = GTestLog::construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                305
            )
        );
        print_str(
            print_str(
                print_str(
                    print_str(t.get_stream(), c"Condition 0 <= begin && begin <= size failed. ".p()),
                    c"Invalid shuffle range start ".p(),
                )
                .shl_i32(begin),
                c": must be in range [0, ".p(),
            )
            .shl_i32(size),
            c"].".p(),
        );
    }
    if !is_true(begin <= end && end <= size) {
        rt::object!(
            t = GTestLog::construct(
                GTestLogSeverity::GTEST_FATAL,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                308
            )
        );
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(t.get_stream(), c"Condition begin <= end && end <= size failed. ".p()),
                        c"Invalid shuffle range finish ".p(),
                    )
                    .shl_i32(end),
                    c": must be in range [".p(),
                )
                .shl_i32(begin),
                c", ".p(),
            )
            .shl_i32(size),
            c"].".p(),
        );
    }
    // Fisher-Yates shuffle, from
    // https://en.wikipedia.org/wiki/Fisher-Yates_shuffle
    let mut range_width = end.wrapping_sub(begin);
    while range_width >= 2 {
        let last_in_range = begin.wrapping_add(range_width).wrapping_sub(1);
        let selected = begin.wrapping_add(random.generate(range_width as u32) as i32);
        swap_mut(v.index_mut(selected as usize), v.index_mut(last_in_range as usize));
        range_width -= 1;
    }
}

/// Performs an in-place shuffle of the vector's elements.
#[inline]
pub unsafe fn shuffle(random: Ptr<Random>, v: Ptr<vector<i32, allocator<i32>>>) {
    shuffle_range(random, 0, v.size() as i32, v);
}

pub unsafe fn delete_plain_environment(p0: *mut Environment) { delete_environment(Ptr::new(p0)) }

/// A function for deleting an object.  Handy for being used as a
/// functor.
pub unsafe fn delete_environment(x: Ptr<Environment>) {
    if !x.is_null() {
        x.delete();
    }
}

pub unsafe fn delete_plain_test_event_listener(p0: *mut TestEventListener) { delete_test_event_listener(Ptr::new(p0)) }

pub unsafe fn delete_test_event_listener(x: Ptr<TestEventListener>) {
    if !x.is_null() {
        x.delete();
    }
}

pub unsafe fn delete_plain_test_info(p0: *mut TestInfo) { delete_test_info(Ptr::new(p0)) }

pub unsafe fn delete_test_info(x: Ptr<TestInfo>) {
    if !x.is_null() {
        x.destroy();
        rt::operator_delete(x.cast::<rt::c_void>());
    }
}

pub unsafe fn delete_plain_test_suite(p0: *mut TestSuite) { delete_test_suite(Ptr::new(p0)) }

pub unsafe fn delete_test_suite(x: Ptr<TestSuite>) {
    if !x.is_null() {
        x.delete();
    }
}

/// A predicate that checks the key of a TestProperty against a known key.
///
/// TestPropertyKeyIs is copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestPropertyKeyIs {
    pub key: string,
}

impl TestPropertyKeyIs {
    #[inline]
    pub unsafe fn destroy(&self) { self.key.destroy(); }

    /// Constructor.
    ///
    /// TestPropertyKeyIs has NO default constructor.
    #[inline]
    pub unsafe fn new(key: Ptr<string>) -> Self { Self { key: string::new_copy(key) } }

    /// Returns true if and only if the test name of test property matches on key.
    #[inline]
    pub unsafe fn call(&self, test_property: Ptr<TestProperty>) -> bool { eq_str(self.key.p(), test_property.key()) }
}

impl rt::Destroy for TestPropertyKeyIs {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestPropertyKeyIs) { TestPropertyKeyIs::destroy(&*this) }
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
    pub vptr: Ptr<rt::Table>,
}

impl OsStackTraceGetterInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(OS_STACK_TRACE_GETTER_INTERFACE_VTABLE)) } }

    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<OsStackTraceGetterInterfaceVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetterInterfaceVtable {
    pub destroy: unsafe fn(*mut OsStackTraceGetterInterface),
    pub delete: unsafe fn(*mut OsStackTraceGetterInterface),
    pub current_stack_trace: unsafe fn(*mut string, *mut OsStackTraceGetterInterface, i32, i32),
    pub upon_leaving_g_test: unsafe fn(*mut OsStackTraceGetterInterface),
}

pub static OS_STACK_TRACE_GETTER_INTERFACE_VTABLE: rt::Const<(rt::VTable<OsStackTraceGetterInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OsStackTraceGetterInterfaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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

rt::derives!(OsStackTraceGetter, base: OsStackTraceGetterInterface);

impl OsStackTraceGetter {
    #[inline]
    pub unsafe fn destroy(&self) { OsStackTraceGetterInterface::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: OsStackTraceGetterInterface::new() };
        this.vptr = Ptr::new(rt::table!(OS_STACK_TRACE_GETTER_VTABLE));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OsStackTraceGetterVtable {
    pub destroy: unsafe fn(*mut OsStackTraceGetter),
    pub delete: unsafe fn(*mut OsStackTraceGetter),
    pub current_stack_trace: unsafe fn(*mut string, *mut OsStackTraceGetter, i32, i32),
    pub upon_leaving_g_test: unsafe fn(*mut OsStackTraceGetter),
}

pub static OS_STACK_TRACE_GETTER_VTABLE: rt::Const<(rt::VTable<OsStackTraceGetterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OsStackTraceGetterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            current_stack_trace: |p0, p1, p2, p3| unsafe { (*p1).current_stack_trace(Ptr::new(p0), p2, p3) },
            upon_leaving_g_test: |p0| unsafe { (*p0).upon_leaving_g_test() },
        },
    },));

/// Information about a Google Test trace point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceInfo {
    pub file: Ptr<i8>,
    pub line: i32,
    pub message: string,
}

impl TraceInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { file: Ptr::null(), line: 0, message: string::new() } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { file: other.file, line: other.line, message: string::new_copy(other.message.p()) }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { file: other.file, line: other.line, message: string::new_move(other.message.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }
}

rt::forward!(TraceInfo as NewWithZone<Ptr<TraceInfo>, false, (), (), (), false>: new(other: Ptr<TraceInfo>) -> Self = Self::new_move);

impl rt::Destroy for TraceInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceInfo) { TraceInfo::destroy(&*this) }
}

/// This is the default global test part result reporter used in UnitTestImpl.
/// This class should only be used by UnitTestImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultGlobalTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub unit_test: Ptr<UnitTestImpl>,
}

rt::derives!(DefaultGlobalTestPartResultReporter, base: TestPartResultReporterInterface);

impl DefaultGlobalTestPartResultReporter {
    #[inline]
    pub unsafe fn destroy(&self) { TestPartResultReporterInterface::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultGlobalTestPartResultReporterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        report_test_part_result: |p0, p1| unsafe { (*p0).report_test_part_result(Ptr::new(p1)) },
    },
},));

/// This is the default per thread test part result reporter used in
/// UnitTestImpl. This class should only be used by UnitTestImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultPerThreadTestPartResultReporter {
    pub base: TestPartResultReporterInterface,
    pub unit_test: Ptr<UnitTestImpl>,
}

rt::derives!(DefaultPerThreadTestPartResultReporter, base: TestPartResultReporterInterface);

impl DefaultPerThreadTestPartResultReporter {
    #[inline]
    pub unsafe fn destroy(&self) { TestPartResultReporterInterface::destroy(self); }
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
    type_info: ptr::null(),
    slots: DefaultPerThreadTestPartResultReporterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        report_test_part_result: |p0, p1| unsafe { (*p0).report_test_part_result(Ptr::new(p1)) },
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
    pub vptr: Ptr<rt::Table>,
    /// The UnitTest object that owns this implementation object.
    pub parent: Ptr<UnitTest>,
    /// The working directory when the first TEST() or TEST_F() was
    /// executed.
    pub original_working_dir: FilePath,
    /// The default test part result reporters.
    pub default_global_test_part_result_reporter: DefaultGlobalTestPartResultReporter,
    pub default_per_thread_test_part_result_reporter: DefaultPerThreadTestPartResultReporter,
    /// Points to (but doesn't own) the global test part result reporter.
    pub global_test_part_result_reporter: Ptr<TestPartResultReporterInterface>,
    /// Protects read and write access to global_test_part_result_reporter.
    pub global_test_part_result_reporter_mutex: Mutex,
    /// Points to (but doesn't own) the per-thread test part result reporter.
    pub per_thread_test_part_result_reporter: ThreadLocal<Ptr<TestPartResultReporterInterface>>,
    /// The vector of environments that need to be set-up/torn-down
    /// before/after the tests are run.
    pub environments: vector<Ptr<Environment>, allocator<Ptr<Environment>>>,
    /// The vector of TestSuites in their original order.  It owns the
    /// elements in the vector.
    pub test_suites: vector<Ptr<TestSuite>, allocator<Ptr<TestSuite>>>,
    /// The set of TestSuites by name.
    pub test_suites_by_name: UnorderedMapTestSuite,
    /// Provides a level of indirection for the test suite list to allow
    /// easy shuffling and restoring the test suite order.  The i-th
    /// element of this vector is the index of the i-th test suite in the
    /// shuffled order.
    pub test_suite_indices: vector<i32, allocator<i32>>,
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
    pub current_test_suite: Ptr<TestSuite>,
    /// This points to the TestInfo for the currently running test.  It
    /// changes as Google Test goes through one test after another.  When
    /// no test is running, this is set to NULL and Google Test stores
    /// assertion results in ad_hoc_test_result.  Initially NULL.
    pub current_test_info: Ptr<TestInfo>,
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
    pub os_stack_trace_getter: Ptr<OsStackTraceGetterInterface>,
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
    pub internal_run_death_test_flag: unique_ptr<InternalRunDeathTestFlag, default_delete<InternalRunDeathTestFlag>>,
    pub death_test_factory: unique_ptr<DeathTestFactory, default_delete<DeathTestFactory>>,
    /// A per-thread stack of traces created by the SCOPED_TRACE() macro.
    pub gtest_trace_stack: ThreadLocal<vector<TraceInfo, allocator<TraceInfo>>>,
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
    pub unsafe fn start_timestamp(&self) -> isize { self.start_timestamp }

    /// Gets the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(&self) -> isize { self.elapsed_time }

    /// Returns true if and only if the unit test passed (i.e. all test suites
    /// passed).
    #[inline]
    pub unsafe fn passed(&self) -> bool { !self.failed() }

    /// Returns true if and only if the unit test failed (i.e. some test suite
    /// failed or something outside of all tests failed).
    #[inline]
    pub unsafe fn failed(&self) -> bool { self.failed_test_suite_count() > 0 || self.ad_hoc_test_result().failed() }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    #[inline]
    pub unsafe fn get_test_suite(&self, i: i32) -> Ptr<TestSuite> {
        let index = get_element_or(self.test_suite_indices.p(), i, -1);
        if index < 0 { Ptr::null() } else { *self.test_suites.index(index as usize) }
    }

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn get_test_case(&self, i: i32) -> Ptr<TestSuite> { self.get_test_suite(i) }

    /// Gets the i-th test suite among all the test suites. i can range from 0 to
    /// total_test_suite_count() - 1. If i is not in that range, returns NULL.
    #[inline]
    pub unsafe fn get_mutable_suite_case(&self, i: i32) -> Ptr<TestSuite> {
        let index = get_element_or(self.test_suite_indices.p(), i, -1);
        if index < 0 { Ptr::null() } else { *self.test_suites.index_mut(index as usize) }
    }

    /// Provides access to the event listener list.
    #[inline]
    pub unsafe fn listeners(&self) -> Ptr<TestEventListeners> { self.listeners.p() }

    /// Returns the TestResult for the ad hoc test.
    #[inline]
    pub unsafe fn ad_hoc_test_result(&self) -> Ptr<TestResult> { self.ad_hoc_test_result.p() }

    /// Adds a TestInfo to the unit test.
    ///
    /// Arguments:
    ///
    ///   set_up_tc:    pointer to the function that sets up the test suite
    ///   tear_down_tc: pointer to the function that tears down the test suite
    ///   test_info:    the TestInfo object
    #[inline]
    pub unsafe fn add_test_info(
        &self,
        set_up_tc: Option<unsafe fn()>,
        tear_down_tc: Option<unsafe fn()>,
        test_info: Ptr<TestInfo>,
    ) {
        // In order to support thread-safe death tests, we need to
        // remember the original working directory when the test program
        // was first invoked.  We cannot do this in RUN_ALL_TESTS(), as
        // the user may have changed the current directory before calling
        // RUN_ALL_TESTS().  Therefore we capture the current directory in
        // add_test_info(), which is called to register a TEST or TEST_F
        // before main() is reached.
        if self.original_working_dir.is_empty() {
            {
                rt::object!(t = FilePath::get_current_dir());
                self.original_working_dir.assign_move(t);
            }
            if !is_true(!self.original_working_dir.is_empty()) {
                rt::object!(
                    t = GTestLog::construct(
                        GTestLogSeverity::GTEST_FATAL,
                        c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                        685
                    )
                );
                print_str(
                    print_str(t.get_stream(), c"Condition !original_working_dir_.IsEmpty() failed. ".p()),
                    c"Failed to get the current working directory.".p(),
                );
            }
        }
        self.get_test_suite_string(test_info.test_suite_name.p(), test_info.type_param(), set_up_tc, tear_down_tc)
            .add_test_info(test_info);
    }

    /// Returns ParameterizedTestSuiteRegistry object used to keep track of
    /// value-parameterized tests and instantiate and register them.
    #[inline]
    pub unsafe fn parameterized_test_registry(&self) -> Ptr<ParameterizedTestSuiteRegistry> {
        self.parameterized_test_registry.p()
    }

    #[inline]
    pub unsafe fn ignored_parameterized_test_suites(&self) -> Ptr<SetStringString> {
        self.ignored_parameterized_test_suites.p()
    }

    /// Returns TypeParameterizedTestSuiteRegistry object used to keep track of
    /// type-parameterized tests and instantiations of them.
    #[inline]
    pub unsafe fn type_parameterized_test_registry(&self) -> Ptr<TypeParameterizedTestSuiteRegistry> {
        self.type_parameterized_test_registry.p()
    }

    pub unsafe fn run_all_tests_plain(p0: *mut Self) -> bool { (*p0).run_all_tests() }

    /// Clears the results of all tests, except the ad hoc tests.
    #[inline]
    pub unsafe fn clear_non_ad_hoc_test_result(&self) {
        for_each(self.test_suites.p(), Some(TestSuite::clear_test_suite_result_plain));
    }

    #[inline]
    pub unsafe fn current_test_suite(&self) -> Ptr<TestSuite> { self.current_test_suite }

    #[inline]
    pub unsafe fn current_test_info_mut(&self) -> Ptr<TestInfo> { self.current_test_info }

    #[inline]
    pub unsafe fn current_test_info(&self) -> Ptr<TestInfo> { self.current_test_info }

    /// Returns the vector of environments that need to be set-up/torn-down
    /// before/after the tests are run.
    #[inline]
    pub unsafe fn environments(&self) -> Ptr<vector<Ptr<Environment>, allocator<Ptr<Environment>>>> {
        self.environments.p()
    }

    /// Getters for the per-thread Google Test trace stack.
    #[inline]
    pub unsafe fn gtest_trace_stack(&self) -> Ptr<vector<TraceInfo, allocator<TraceInfo>>> {
        self.gtest_trace_stack.pointer_mut::<DefaultValueHolderFactory<vector<TraceInfo, allocator<TraceInfo>>>>()
    }

    #[inline]
    pub unsafe fn init_death_test_subprocess_control_info(&self) {
        self.internal_run_death_test_flag.reset::<(), (), (), ()>(parse_internal_run_death_test_flag());
    }

    /// Returns a pointer to the parsed --gtest_internal_run_death_test
    /// flag, or NULL if that flag was not specified.
    /// This information is useful only in a death test child process.
    /// Must not be called before a call to InitGoogleTest.
    #[inline]
    pub unsafe fn internal_run_death_test_flag(&self) -> Ptr<InternalRunDeathTestFlag> {
        self.internal_run_death_test_flag.get()
    }

    /// Returns a pointer to the current death test factory.
    #[inline]
    pub unsafe fn death_test_factory(&self) -> Ptr<DeathTestFactory> { self.death_test_factory.get() }

    /// Gets the random seed used at the start of the current test iteration.
    #[inline]
    pub unsafe fn random_seed(&self) -> i32 { self.random_seed }

    /// Gets the random number generator.
    #[inline]
    pub unsafe fn random(&self) -> Ptr<Random> { self.random.p() }

    /// Returns the value of GTEST_FLAG(catch_exceptions) at the moment
    /// UnitTest::Run() starts.
    #[inline]
    pub unsafe fn catch_exceptions(&self) -> bool { self.catch_exceptions }

    /// Used by UnitTest::Run() to capture the state of
    /// GTEST_FLAG(catch_exceptions) at the moment it starts.
    #[inline]
    pub unsafe fn set_catch_exceptions(&self, value: bool) { self.m().catch_exceptions = value; }

    /// Sets the TestSuite object for the test that's currently running.
    #[inline]
    pub unsafe fn set_current_test_suite(&self, a_current_test_suite: Ptr<TestSuite>) {
        self.m().current_test_suite = a_current_test_suite;
    }

    /// Sets the TestInfo object for the test that's currently running.  If
    /// current_test_info is NULL, the assertion results will be stored in
    /// ad_hoc_test_result.
    #[inline]
    pub unsafe fn set_current_test_info(&self, a_current_test_info: Ptr<TestInfo>) {
        self.m().current_test_info = a_current_test_info;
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
    type_info: ptr::null(),
    slots: UnitTestImplVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

/// Convenience function for accessing the global UnitTest
/// implementation object.
#[inline]
pub unsafe fn get_unit_test_impl() -> Ptr<UnitTestImpl> { UnitTest::get_instance().impl_mut() }

/// Attempts to parse a string into a positive integer pointed to by the
/// number parameter.  Returns true if that is possible.
/// GTEST_HAS_DEATH_TEST implies that we have ::std::string, so we can use
/// it here.
pub unsafe fn parse_natural_number(str_: Ptr<string>, number: Ptr<i32>) -> bool {
    // Fail fast if the given string does not begin with a digit;
    // this bypasses strtoXXX's "optional leading whitespace and plus
    // or minus sign" semantics, which are undesirable here.
    if str_.empty() || !is_digit(*str_.index(0)) {
        return false;
    }
    *__errno_location() = 0;
    let mut end = Ptr::<i8>::null();
    // BiggestConvertible is the largest integer type that system-provided
    // string-to-number conversion routines can return.
    let parsed = strtoull(str_.c_str().raw(), end.p().raw(), 10); // NOLINT
    let parse_success = *end == 0 && *__errno_location() == 0;
    gtest_check_!(
        size_of::<i32>() <= size_of::<u64>(),
        c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h",
        1018,
        c"Condition sizeof(Integer) <= sizeof(parsed) failed. "
    );
    let result = parsed as i32;
    if parse_success && result as u64 == parsed {
        *number.m() = result;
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
    pub socket_writer: unique_ptr<AbstractSocketWriter, default_delete<AbstractSocketWriter>>,
}

rt::derives!(StreamingListener, base: EmptyTestEventListener);

impl StreamingListener {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STREAMING_LISTENER_VTABLE));
        self.socket_writer.destroy::<(), (), (), ()>();
        EmptyTestEventListener::destroy(self);
    }
}

/// Abstract base class for writing strings to a socket.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractSocketWriter {
    pub vptr: Ptr<rt::Table>,
}

impl AbstractSocketWriter {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<AbstractSocketWriterVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_close_connection(&self) {
        ((*self.p().cast::<Ptr<AbstractSocketWriterVtable>>()).close_connection)(self.p().raw())
    }

    /// Closes the socket.
    #[inline]
    pub unsafe fn close_connection(&self) {}

    /// Sends a string and a newline to the socket.
    #[inline]
    pub unsafe fn send_ln(&self, message: Ptr<string>) {
        rt::object!(string, t = add_string_copy(message, c"\n".p()));
        self.p().cast::<SocketWriter>().send(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AbstractSocketWriterVtable {
    pub destroy: unsafe fn(*mut AbstractSocketWriter),
    pub delete: unsafe fn(*mut AbstractSocketWriter),
    pub send: unsafe fn(*mut AbstractSocketWriter, *const string),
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
    pub host_name: string,
    pub port_num: string,
}

rt::derives!(SocketWriter, base: AbstractSocketWriter);

impl SocketWriter {
    #[inline]
    pub unsafe fn construct(&self, host: Ptr<string>, port: Ptr<string>) {
        *self.p().cast::<AbstractSocketWriter>().m() = AbstractSocketWriter::new();
        self.m().vptr = Ptr::new(rt::table!(SOCKET_WRITER_VTABLE));
        self.m().sockfd = -1;
        self.m().host_name = string::new_copy(host);
        self.m().port_num = string::new_copy(port);
        self.make_connection();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(SOCKET_WRITER_VTABLE));
        if self.sockfd != -1 {
            self.close_connection();
        }
        self.port_num.destroy();
        self.host_name.destroy();
        AbstractSocketWriter::destroy(self);
    }

    /// Sends a string to the socket.
    #[inline]
    pub unsafe fn send(&self, message: Ptr<string>) {
        if !is_true(self.sockfd != -1) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                    1087
                )
            );
            print_str(
                print_str(t.get_stream(), c"Condition sockfd_ != -1 failed. ".p()),
                c"Send() can be called only when there is a connection.".p(),
            );
        }
        let len = message.length();
        if write(self.sockfd, message.c_str().raw() as *const rt::c_void, len) != len as isize {
            rt::temp!(t, GTestLog);
            t.p().construct(
                GTestLogSeverity::GTEST_WARNING,
                c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                1092,
            );
            print_string(
                print_str(
                    print_string(
                        print_str(t.live().get_stream(), c"stream_result_to: failed to stream to ".p()),
                        self.host_name.p(),
                    ),
                    c":".p(),
                ),
                self.port_num.p(),
            );
        }
    }

    /// Closes the socket.
    #[inline]
    pub unsafe fn close_connection(&self) {
        if !is_true(self.sockfd != -1) {
            rt::object!(
                t = GTestLog::construct(
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/src/gtest-internal-inl.h".p(),
                    1103
                )
            );
            print_str(
                print_str(t.get_stream(), c"Condition sockfd_ != -1 failed. ".p()),
                c"CloseConnection() can be called only when there is a connection.".p(),
            );
        }
        close(self.sockfd);
        self.m().sockfd = -1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SocketWriterVtable {
    pub destroy: unsafe fn(*mut SocketWriter),
    pub delete: unsafe fn(*mut SocketWriter),
    pub send: unsafe fn(*mut SocketWriter, *const string),
    pub close_connection: unsafe fn(*mut SocketWriter),
}

impl AbstractSocketWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ABSTRACT_SOCKET_WRITER_VTABLE)) } }
}

pub static ABSTRACT_SOCKET_WRITER_VTABLE: rt::Const<(rt::VTable<AbstractSocketWriterVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AbstractSocketWriterVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            send: |p0, p1| rt::pure_virtual(),
            close_connection: |p0| unsafe { (*p0).close_connection() },
        },
    },));

pub static SOCKET_WRITER_VTABLE: rt::Const<(rt::VTable<SocketWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SocketWriterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send: |p0, p1| unsafe { (*p0).send(Ptr::new(p1)) },
        close_connection: |p0| unsafe { (*p0).close_connection() },
    },
},));

impl StreamingListener {
    #[inline]
    pub unsafe fn new(host: Ptr<string>, port: Ptr<string>) -> Self {
        let mut this = Self {
            base: EmptyTestEventListener::new(),
            socket_writer: unique_ptr::with_ptr(
                ({
                    let p = rt::operator_new(size_of::<SocketWriter>()).cast::<SocketWriter>();
                    p.construct(host, port);
                    p
                })
                .cast(),
            ),
        };
        this.vptr = Ptr::new(rt::table!(STREAMING_LISTENER_VTABLE));
        this.start();
        this
    }

    #[inline]
    pub unsafe fn on_test_program_start(&self, p1: Ptr<UnitTest>) {
        self.send_ln(Ptr::to(
            &mut rt::scoped(string::with_value(c"event=TestProgramStart".p(), rt::zeroed!(allocator<i8>))).0,
        ));
    }

    #[inline]
    pub unsafe fn on_test_program_end(&self, unit_test: Ptr<UnitTest>) {
        // Note that Google Test current only report elapsed time for each
        // test iteration, not for the entire test program.
        {
            rt::object!(string, t = self.format_bool(unit_test.passed()));
            rt::object!(string, t_2 = add_str(c"event=TestProgramEnd&passed=".p(), t));
            self.send_ln(t_2);
        }
        // Notify the streaming server to stop.
        self.socket_writer.dyn_close_connection();
    }

    #[inline]
    pub unsafe fn on_test_iteration_start(&self, p1: Ptr<UnitTest>, iteration: i32) {
        rt::object!(string, t = streamable_to_string::<i32, i32>(iteration.p()));
        rt::object!(string, t_2 = add_str(c"event=TestIterationStart&iteration=".p(), t));
        self.send_ln(t_2);
    }

    #[inline]
    pub unsafe fn on_test_iteration_end(&self, unit_test: Ptr<UnitTest>, p2: i32) {
        rt::object!(string, t = self.format_bool(unit_test.passed()));
        rt::object!(string, t_4 = add_str(c"event=TestIterationEnd&passed=".p(), t));
        rt::object!(string, t_3 = add_string(t_4, c"&elapsed_time=".p()));
        let mut t_5 = unit_test.elapsed_time();
        rt::object!(string, t_6 = streamable_to_string::<isize, isize>(t_5.p()));
        rt::object!(string, t_2 = add_string_string(t_3, t_6));
        rt::object!(string, t_7 = add_string(t_2, c"ms".p()));
        self.send_ln(t_7);
    }

    /// Note that "event=TestCaseStart" is a wire format and has to remain
    /// "case" for compatibility
    #[inline]
    pub unsafe fn on_test_suite_start(&self, test_suite: Ptr<TestSuite>) {
        rt::scoped!(string, t = string::with_value(c"event=TestCaseStart&name=".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), test_suite.name()));
        self.send_ln(t_2);
    }

    /// Note that "event=TestCaseEnd" is a wire format and has to remain
    /// "case" for compatibility
    #[inline]
    pub unsafe fn on_test_suite_end(&self, test_suite: Ptr<TestSuite>) {
        rt::object!(string, t = self.format_bool(test_suite.passed()));
        rt::object!(string, t_4 = add_str(c"event=TestCaseEnd&passed=".p(), t));
        rt::object!(string, t_3 = add_string(t_4, c"&elapsed_time=".p()));
        let mut t_5 = test_suite.elapsed_time();
        rt::object!(string, t_6 = streamable_to_string::<isize, isize>(t_5.p()));
        rt::object!(string, t_2 = add_string_string(t_3, t_6));
        rt::object!(string, t_7 = add_string(t_2, c"ms".p()));
        self.send_ln(t_7);
    }

    #[inline]
    pub unsafe fn on_test_start(&self, test_info: Ptr<TestInfo>) {
        rt::scoped!(string, t = string::with_value(c"event=TestStart&name=".p(), rt::zeroed!(allocator<i8>)));
        rt::object!(string, t_2 = add_string(t.p(), test_info.name()));
        self.send_ln(t_2);
    }

    #[inline]
    pub unsafe fn on_test_end(&self, test_info: Ptr<TestInfo>) {
        rt::object!(string, t = self.format_bool(test_info.result().passed()));
        rt::object!(string, t_4 = add_str(c"event=TestEnd&passed=".p(), t));
        rt::object!(string, t_3 = add_string(t_4, c"&elapsed_time=".p()));
        let mut t_5 = test_info.result().elapsed_time();
        rt::object!(string, t_6 = streamable_to_string::<isize, isize>(t_5.p()));
        rt::object!(string, t_2 = add_string_string(t_3, t_6));
        rt::object!(string, t_7 = add_string(t_2, c"ms".p()));
        self.send_ln(t_7);
    }

    #[inline]
    pub unsafe fn on_test_part_result(&self, test_part_result: Ptr<TestPartResult>) {
        let mut file_name = test_part_result.file_name();
        if file_name.is_null() {
            file_name = Ptr::new(rt::EMPTY.as_ptr());
        }
        rt::object!(string, t = Self::url_encode(file_name));
        rt::object!(string, t_5 = add_str(c"event=TestPartResult&file=".p(), t));
        rt::object!(string, t_4 = add_string(t_5, c"&line=".p()));
        let mut t_6 = test_part_result.line_number();
        rt::object!(string, t_7 = streamable_to_string::<i32, i32>(t_6.p()));
        rt::object!(string, t_3 = add_string_string(t_4, t_7));
        rt::object!(string, t_2 = add_string(t_3, c"&message=".p()));
        rt::object!(string, t_8 = Self::url_encode(test_part_result.message()));
        rt::object!(string, t_9 = add_string_string(t_2, t_8));
        self.send_ln(t_9);
    }

    /// Sends the given message and a newline to the socket.
    #[inline]
    pub unsafe fn send_ln(&self, message: Ptr<string>) { self.socket_writer.send_ln(message); }

    /// Called at the start of streaming to notify the receiver what
    /// protocol we are using.
    #[inline]
    pub unsafe fn start(&self) {
        self.send_ln(Ptr::to(
            &mut rt::scoped(string::with_value(
                c"gtest_streaming_protocol_version=1.0".p(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ));
    }

    #[inline]
    pub unsafe fn format_bool(&self, ret: Ptr<string>, value: bool) {
        *ret.m() = string::with_value(
            (if value { Ptr::new(rt::literal(b"1\0")) } else { Ptr::new(rt::literal(b"0\0")) }).cast(),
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
        type_info: ptr::null(),
        slots: StreamingListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_test_program_start: |p0, p1| unsafe { (*p0).on_test_program_start(Ptr::new(p1)) },
            on_test_iteration_start: |p0, p1, p2| unsafe { (*p0).on_test_iteration_start(Ptr::new(p1), p2) },
            on_environments_set_up_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_set_up_start(Ptr::new(p1))
            },
            on_environments_set_up_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_set_up_end(Ptr::new(p1))
            },
            on_test_suite_start: |p0, p1| unsafe { (*p0).on_test_suite_start(Ptr::new(p1)) },
            on_test_case_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_case_start(Ptr::new(p1))
            },
            on_test_start: |p0, p1| unsafe { (*p0).on_test_start(Ptr::new(p1)) },
            on_test_disabled: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_disabled(Ptr::new(p1))
            },
            on_test_part_result: |p0, p1| unsafe { (*p0).on_test_part_result(Ptr::new(p1)) },
            on_test_end: |p0, p1| unsafe { (*p0).on_test_end(Ptr::new(p1)) },
            on_test_suite_end: |p0, p1| unsafe { (*p0).on_test_suite_end(Ptr::new(p1)) },
            on_test_case_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_test_case_end(Ptr::new(p1))
            },
            on_environments_tear_down_start: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_tear_down_start(Ptr::new(p1))
            },
            on_environments_tear_down_end: |p0, p1| unsafe {
                Ptr::new(p0 as *mut EmptyTestEventListener).on_environments_tear_down_end(Ptr::new(p1))
            },
            on_test_iteration_end: |p0, p1, p2| unsafe { (*p0).on_test_iteration_end(Ptr::new(p1), p2) },
            on_test_program_end: |p0, p1| unsafe { (*p0).on_test_program_end(Ptr::new(p1)) },
        },
    },));
