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
// From third_party/googletest/src/googletest/include/gtest/gtest.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_eq_T_T_198_12cd5, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_3dab3, __Cr_unique_ptr_b9cf3, unique_ptr_GTestFlagSaver};
use crate::lib::__optional::comparison::__Cr_op_eq_T_nullopt_t_129_c3e91;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_TestInfo_ptr, vector_TestPartResult, vector_TestProperty, vector_i32};
use crate::lib::array::{__Cr_array_b7f31, op_eq};
use crate::lib::ios::ios_base;
use crate::lib::sstream::stringstream;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::src::base::flags::Flags;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{StrongAlias, base_op_eq_T_T_53011};
use crate::src::compiler::turboshaft::types::{FloatType, Type, WordType};
use crate::src::maglev::maglev_kna_map::KnaMap_const_iterator;
use crate::src::objects::tagged::{Tagged_Object, internal_Tagged_c3d49};
use crate::src::utils::bit_vector::BitVector_IteratorBase;
use crate::test_::common::copies::lib::__memory::unique_ptr::op_eq_const_string_6f57;
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_FailureTest;
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonFailureMessage_T_mutrtcvoid_ref_465, FormatForComparisonFailureMessage_bool_ref,
    FormatForComparisonFailureMessage_f32_f32, FormatForComparisonFailureMessage_f64_ref,
    FormatForComparisonFailureMessage_i32_ref, FormatForComparisonFailureMessage_i8_array_ref_string_ref_465,
    FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465, FormatForComparisonFailureMessage_nullopt_t_ref,
    FormatForComparisonFailureMessage_optional_f64_nullopt_t, FormatForComparisonFailureMessage_u32_ref,
    FormatForComparisonFailureMessage_usize_ref, internal_FormatForComparisonFailureMessage_T_T_465_1868b,
    internal_FormatForComparisonFailureMessage_T_T_465_1f887, internal_FormatForComparisonFailureMessage_T_T_465_22d15,
    internal_FormatForComparisonFailureMessage_T_T_465_2a659, internal_FormatForComparisonFailureMessage_T_T_465_3bfab,
    internal_FormatForComparisonFailureMessage_T_T_465_403c5, internal_FormatForComparisonFailureMessage_T_T_465_7fbcb,
    internal_FormatForComparisonFailureMessage_T_T_465_9291d, internal_FormatForComparisonFailureMessage_T_T_465_d78c5,
    internal_FormatForComparisonFailureMessage_T_T_465_d99df, internal_FormatForComparisonFailureMessage_T_T_465_e151d,
    internal_FormatForComparisonFailureMessage_T_T_465_fae6f,
    internal_FormatForComparisonFailureMessage_i8_ref_T_465_f8613,
    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResult_Type,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, FloatingPoint, SuiteApiResolver, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::Mutex;
use crate::third_party::googletest::src::googletest::src::gtest::{
    EqFailure, FailureTest, InsertSyntheticTestCase_Lambda, MakeAndRegisterTestInfo, StringStreamToString,
    TestEventRepeater, TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{AssertionFailure, AssertionSuccess};
use crate::third_party::googletest::src::googletest::src::gtest_internal::UnitTestImpl;
use crate::third_party::wasm_api::wasm::destroyer;
#[cfg(feature = "unittests")]
use crate::include::cppgc::persistent::{internal_op_eq_T_T_275_42e99, internal_op_eq_T_T_275_7cc17, op_eq_325};
#[cfg(feature = "unittests")]
use crate::include::v8_traced_handle::op_ne;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::turboshaft_typer_unittest::{Slices, op_le};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::v8_traced_handle::op_eq_Object;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{DerivedGCed, GCed};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonFailureMessage_Tagged_Object_ref, FormatForComparisonFailureMessage_Type_ref,
    FormatForComparisonFailureMessage_i8_array_ref_T_465, FormatForComparisonFailureMessage_string_ref,
    FormatForComparisonFailureMessage_string_view_ref, FormatForComparisonFailureMessage_u8_array_ref,
    internal_FormatForComparisonFailureMessage_T_T_465_44de3, internal_FormatForComparisonFailureMessage_T_T_465_5e549,
    internal_FormatForComparisonFailureMessage_T_T_465_66ecf, internal_FormatForComparisonFailureMessage_T_T_465_89c81,
    internal_FormatForComparisonFailureMessage_T_T_465_96d0f, internal_FormatForComparisonFailureMessage_T_T_465_dee53,
    internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985,
    internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807,
};

/// The upper limit for valid stack trace depths.
pub const kMaxStackTraceDepth: i32 = 100;

/// The abstract class that all tests inherit from.
///
/// In Google Test, a unit test program contains one or many TestSuites, and
/// each TestSuite contains one or many Tests.
///
/// When you define a test using the TEST macro, you don't need to
/// explicitly derive from Test - the TEST macro automatically does
/// this for you.
///
/// The only time you derive from Test is when defining a test fixture
/// to be used in a TEST_F.  For example:
///
///   class FooTest : public testing::Test {
///    protected:
///     void SetUp() override { ... }
///     void TearDown() override { ... }
///     ...
///   };
///
///   TEST_F(FooTest, Bar) { ... }
///   TEST_F(FooTest, Baz) { ... }
///
/// Test is not copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Test_vtable {
    pub destroy: unsafe fn(*mut Test),
    pub delete: unsafe fn(*mut Test),
    pub SetUp: unsafe fn(*mut Test),
    pub TearDown: unsafe fn(*mut Test),
    pub TestBody: unsafe fn(*mut Test),
    pub Setup: unsafe fn(*mut Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Test {
    pub vptr: *const rt::Table,
    pub gtest_flag_saver_: unique_ptr_GTestFlagSaver,
}

pub static Test_VTABLE: rt::Const<(rt::VTable<Test_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Test_vtable {
        destroy: Test::dtor,
        delete: |p0| unsafe {
            Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: Test::SetUp,
        TearDown: Test::TearDown,
        TestBody: |p0| rt::pure_virtual(),
        Setup: Test::Setup,
    },
},));

impl Test {
    /// Sets up the stuff shared by all tests in this test suite.
    ///
    /// Google Test will call Foo::SetUpTestSuite() before running the first
    /// test in test suite Foo.  Hence a sub-class can define its own
    /// SetUpTestSuite() method to shadow the one defined in the super
    /// class.
    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    /// Tears down the stuff shared by all tests in this test suite.
    ///
    /// Google Test will call Foo::TearDownTestSuite() after running the last
    /// test in test suite Foo.  Hence a sub-class can define its own
    /// TearDownTestSuite() method to shadow the one defined in the super
    /// class.
    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    // Legacy API is deprecated but still available. Use SetUpTestSuite and
    // TearDownTestSuite instead.

    #[inline]
    pub unsafe fn TearDownTestCase() {}

    #[inline]
    pub unsafe fn SetUpTestCase() {}

    pub unsafe fn SetUp_by_pointer(p0: *mut Self) { ((**(p0 as *const *const Test_vtable)).SetUp)(p0) }

    pub unsafe fn TearDown_by_pointer(p0: *mut Self) { ((**(p0 as *const *const Test_vtable)).TearDown)(p0) }

    pub unsafe fn TestBody_by_pointer(p0: *mut Self) { ((**(p0 as *const *const Test_vtable)).TestBody)(p0) }

    /// Deletes self.  We deliberately pick an unusual name for this
    /// internal method to avoid clashing with names used in user TESTs.
    #[inline]
    pub unsafe fn DeleteSelf_(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const Test_vtable)).delete)(this);
        }
    }
}

/// Often a user misspells SetUp() as Setup() and spends a long time
/// wondering why it is never called by Google Test.  The declaration of
/// the following method is solely for catching such an error at
/// compile time:
///
///   - The return type is deliberately chosen to be not void, so it
///   will be a conflict if void Setup() is declared in the user's
///   test fixture.
///
///   - This method is private, so it will be another compiler error
///   if the method is called from the user's test fixture.
///
/// DO NOT OVERRIDE THIS FUNCTION.
///
/// If you see an error about overriding the following function or
/// about it being private, you have mis-spelled SetUp() as Setup().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Test_Setup_should_be_spelled_SetUp {
    pub _empty: u8,
}

impl Test {
    #[inline]
    pub unsafe fn Setup(this: *mut Self) -> *mut Test_Setup_should_be_spelled_SetUp {
        std::ptr::null_mut::<Test_Setup_should_be_spelled_SetUp>()
    }
}

/// A copyable object representing a user specified test property which can be
/// output as a key/value string pair.
///
/// Don't inherit from TestProperty as its destructor is not virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestProperty {
    /// The key supplied by the user.
    pub key_: basic_string<i8>,
    /// The value supplied by the user.
    pub value_: basic_string<i8>,
}

impl rt::Destroy for TestProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestProperty) { TestProperty::dtor(this) }
}

impl TestProperty {
    #[inline]
    pub unsafe fn testing_ctor_TestProperty_ref_7912d(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).key_, &raw const (*p1).key_);
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).value_, &raw const (*p1).value_);
    }

    #[inline]
    pub unsafe fn testing_ctor_TestProperty_ref_c1088(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).key_, &raw mut (*p1).key_);
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, &raw mut (*p1).value_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).value_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).key_);
    }

    /// C'tor.  TestProperty does NOT have a default constructor.
    /// Always use this constructor (with parameters) to create a
    /// TestProperty object.
    #[inline]
    pub unsafe fn ctor_string_view(
        this: *mut Self,
        a_key: basic_string_view<i8, char_traits_i8>,
        a_value: basic_string_view<i8, char_traits_i8>,
    ) {
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).key_, a_key, rt::zeroed!(allocator<i8>));
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).value_, a_value, rt::zeroed!(allocator<i8>));
    }

    /// Gets the user supplied key.
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).key_)
    }

    /// Gets the user supplied value.
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).value_)
    }

    /// Sets a new value, overriding the one supplied in the constructor.
    #[inline]
    pub unsafe fn SetValue(this: *mut Self, new_value: basic_string_view<i8, char_traits_i8>) {
        <basic_string<i8>>::op_assign_string_view_0(&raw mut (*this).value_, new_value);
    }
}

/// The result of a single Test.  This includes a list of
/// TestPartResults, a list of TestProperties, a count of how many
/// death tests there are in the Test, and how much time it took to run
/// the Test.
///
/// TestResult is not copyable.
/// class TestResult
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResult {
    /// Protects mutable state of the property vector and of owned
    /// properties, whose values may be updated.
    pub test_properties_mutex_: Mutex,
    /// The vector of TestPartResults
    pub test_part_results_: vector_TestPartResult,
    /// The vector of TestProperties
    pub test_properties_: vector_TestProperty,
    /// Running count of death tests.
    pub death_test_count_: i32,
    /// The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp_: isize,
    /// The elapsed time, in milliseconds.
    pub elapsed_time_: isize,
}

impl TestResult {
    /// Returns true if and only if the test passed (i.e. no test part failed).
    #[inline]
    pub unsafe fn Passed(this: *const Self) -> bool { !Self::Skipped(this) && !Self::Failed(this) }

    /// Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time_ }

    /// Gets the time of the test case start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp_ }

    /// Sets the start time.
    #[inline]
    pub unsafe fn set_start_timestamp(this: *mut Self, start: isize) { (*this).start_timestamp_ = start; }

    /// Sets the elapsed time.
    #[inline]
    pub unsafe fn set_elapsed_time(this: *mut Self, elapsed: isize) { (*this).elapsed_time_ = elapsed; }

    /// Returns the death test count.
    #[inline]
    pub unsafe fn death_test_count(this: *const Self) -> i32 { (*this).death_test_count_ }

    /// Increments the death test count, returning the new count.
    #[inline]
    pub unsafe fn increment_death_test_count(this: *mut Self) -> i32 {
        (*this).death_test_count_ = (*this).death_test_count_.wrapping_add(1);
        (*this).death_test_count_
    }
}

/// A TestInfo object stores the following information about a test:
///
///   Test suite name
///   Test name
///   Whether the test should be run
///   A function pointer that creates the test object when invoked
///   Test result
///
/// The constructor of TestInfo registers itself with the UnitTest
/// singleton such that the RUN_ALL_TESTS() macro knows which tests to
/// run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInfo {
    /// These fields are immutable properties of the test.
    /// test suite name
    pub test_suite_name_: basic_string<i8>,
    /// Test name
    pub name_: basic_string<i8>,
    /// Name of the parameter type, or NULL if this is not a typed or a
    /// type-parameterized test.
    pub type_param_: __Cr_unique_ptr_b9cf3<basic_string<i8>>,
    /// Text representation of the value parameter, or NULL if this is not a
    /// value-parameterized test.
    pub value_param_: __Cr_unique_ptr_b9cf3<basic_string<i8>>,
    pub location_: CodeLocation,
    /// ID of the test fixture class
    pub fixture_class_id_: *const rt::c_void,
    /// True if and only if this test should run
    pub should_run_: bool,
    /// True if and only if this test is disabled
    pub is_disabled_: bool,
    /// True if this test matches the
    /// user-specified filter.
    pub matches_filter_: bool,
    /// Will be run in another shard.
    pub is_in_another_shard_: bool,
    /// The factory that creates
    /// the test object
    pub factory_: *mut TestFactoryBase,
    /// This field is mutable and needs to be reset before running the
    /// test for the second time.
    pub result_: TestResult,
}

impl TestInfo {
    /// Returns the test suite name.
    #[inline]
    pub unsafe fn test_suite_name(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).test_suite_name_)
    }

    /// Returns the test name.
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_)
    }

    /// Returns the name of the parameter type, or NULL if this is not a typed
    /// or a type-parameterized test.
    #[inline]
    pub unsafe fn type_param(this: *const Self) -> *const i8 {
        if !op_eq_const_string_6f57((*this).type_param_, std::ptr::null_mut::<rt::c_void>()) {
            return <basic_string<i8>>::__Cr_c_str_const_e0295((*this).type_param_.op_arrow());
        }
        std::ptr::null::<i8>()
    }

    /// Returns the text representation of the value parameter, or NULL if this
    /// is not a value-parameterized test.
    #[inline]
    pub unsafe fn value_param(this: *const Self) -> *const i8 {
        if !op_eq_const_string_6f57((*this).value_param_, std::ptr::null_mut::<rt::c_void>()) {
            return <basic_string<i8>>::__Cr_c_str_const_e0295((*this).value_param_.op_arrow());
        }
        std::ptr::null::<i8>()
    }

    /// Returns the file name where this test is defined.
    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).location_.file)
    }

    /// Returns the line where this test is defined.
    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).location_.line }

    /// Return true if this test should not be run because it's in another shard.
    #[inline]
    pub unsafe fn is_in_another_shard(this: *const Self) -> bool { (*this).is_in_another_shard_ }

    /// Returns true if this test should run, that is if the test is not
    /// disabled (or it is disabled but the also_run_disabled_tests flag has
    /// been specified) and its full name matches the user-specified filter.
    ///
    /// Google Test allows the user to filter the tests by their full names.
    /// The full name of a test Bar in test suite Foo is defined as
    /// "Foo.Bar".  Only the tests that match the filter will run.
    ///
    /// A filter is a colon-separated list of glob (not regex) patterns,
    /// optionally followed by a '-' and a colon-separated list of
    /// negative patterns (tests to exclude).  A test is run if it
    /// matches one of the positive patterns and does not match any of
    /// the negative patterns.
    ///
    /// For example, *A*:Foo.* is a filter that matches any string that
    /// contains the character 'A' or starts with "Foo.".
    #[inline]
    pub unsafe fn should_run(this: *const Self) -> bool { (*this).should_run_ }

    /// Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn is_reportable(this: *const Self) -> bool {
        // The XML report includes tests matching the filter, excluding those
        // run in other shards.
        (*this).matches_filter_ && !(*this).is_in_another_shard_
    }

    /// Returns the result of the test.
    #[inline]
    pub unsafe fn result(this: *const Self) -> *const TestResult { &raw const (*this).result_ }

    /// Increments the number of death tests encountered in this test so
    /// far.
    #[inline]
    pub unsafe fn increment_death_test_count(this: *mut Self) -> i32 {
        TestResult::increment_death_test_count(&raw mut (*this).result_)
    }

    #[inline]
    pub unsafe fn ClearTestResult(test_info: *mut Self) { TestResult::Clear(&raw mut (*test_info).result_); }
}

/// A test suite, which consists of a vector of TestInfos.
///
/// TestSuite is not copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuite_vtable {
    pub destroy: unsafe fn(*mut TestSuite),
    pub delete: unsafe fn(*mut TestSuite),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSuite {
    pub vptr: *const rt::Table,
    /// Name of the test suite.
    pub name_: basic_string<i8>,
    /// Name of the parameter type, or NULL if this is not a typed or a
    /// type-parameterized test.
    pub type_param_: __Cr_unique_ptr_b9cf3<basic_string<i8>>,
    /// The vector of TestInfos in their original order.  It owns the
    /// elements in the vector.
    pub test_info_list_: vector_TestInfo_ptr,
    /// Provides a level of indirection for the test list to allow easy
    /// shuffling and restoring the test order.  The i-th element in this
    /// vector is the index of the i-th test in the shuffled test list.
    pub test_indices_: vector_i32,
    /// Pointer to the function that sets up the test suite.
    pub set_up_tc_: Option<unsafe fn()>,
    /// Pointer to the function that tears down the test suite.
    pub tear_down_tc_: Option<unsafe fn()>,
    /// True if and only if any test in this test suite should run.
    pub should_run_: bool,
    /// The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp_: isize,
    /// Elapsed time, in milliseconds.
    pub elapsed_time_: isize,
    /// Holds test properties recorded during execution of SetUpTestSuite and
    /// TearDownTestSuite.
    pub ad_hoc_test_result_: TestResult,
}

pub static TestSuite_VTABLE: rt::Const<(rt::VTable<TestSuite_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestSuite_vtable {
        destroy: TestSuite::dtor,
        delete: |p0| unsafe {
            TestSuite::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl TestSuite {
    /// Gets the name of the TestSuite.
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).name_)
    }

    /// Returns the name of the parameter type, or NULL if this is not a
    /// type-parameterized test suite.
    #[inline]
    pub unsafe fn type_param(this: *const Self) -> *const i8 {
        if !op_eq_const_string_6f57((*this).type_param_, std::ptr::null_mut::<rt::c_void>()) {
            return <basic_string<i8>>::__Cr_c_str_const_e0295((*this).type_param_.op_arrow());
        }
        std::ptr::null::<i8>()
    }

    /// Returns true if any test in this test suite should run.
    #[inline]
    pub unsafe fn should_run(this: *const Self) -> bool { (*this).should_run_ }

    /// Returns true if and only if the test suite passed.
    #[inline]
    pub unsafe fn Passed(this: *const Self) -> bool { !Self::Failed(this) }

    /// Returns true if and only if the test suite failed.
    #[inline]
    pub unsafe fn Failed(this: *const Self) -> bool {
        Self::failed_test_count(this) > 0 || TestResult::Failed(Self::ad_hoc_test_result(this))
    }

    /// Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time_ }

    /// Gets the time of the test suite start, in ms from the start of the
    /// UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp_ }

    /// Returns the TestResult that holds test properties recorded during
    /// execution of SetUpTestSuite and TearDownTestSuite.
    #[inline]
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult { &raw const (*this).ad_hoc_test_result_ }

    /// Gets the (mutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list(this: *mut Self) -> *mut vector_TestInfo_ptr { &raw mut (*this).test_info_list_ }

    /// Gets the (immutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list_const(this: *const Self) -> *const vector_TestInfo_ptr {
        &raw const (*this).test_info_list_
    }

    /// Sets the should_run member.
    #[inline]
    pub unsafe fn set_should_run(this: *mut Self, should: bool) { (*this).should_run_ = should; }

    /// Clears the results of all tests in the given test suite.
    #[inline]
    pub unsafe fn ClearTestSuiteResult(test_suite: *mut Self) { Self::ClearResult(test_suite); }

    /// Runs SetUpTestSuite() for this TestSuite.  This wrapper is needed
    /// for catching exceptions thrown from SetUpTestSuite().
    #[inline]
    pub unsafe fn RunSetUpTestSuite(this: *mut Self) {
        if !(*this).set_up_tc_.is_none() {
            rt::known((*this).set_up_tc_)();
        }
    }

    /// Runs TearDownTestSuite() for this TestSuite.  This wrapper is
    /// needed for catching exceptions thrown from TearDownTestSuite().
    #[inline]
    pub unsafe fn RunTearDownTestSuite(this: *mut Self) {
        if !(*this).tear_down_tc_.is_none() {
            rt::known((*this).tear_down_tc_)();
        }
    }

    /// Returns true if and only if test passed.
    #[inline]
    pub unsafe fn TestPassed(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::Passed(TestInfo::result(test_info))
    }

    /// Returns true if and only if test skipped.
    #[inline]
    pub unsafe fn TestSkipped(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::Skipped(TestInfo::result(test_info))
    }

    /// Returns true if and only if test failed.
    #[inline]
    pub unsafe fn TestFailed(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::Failed(TestInfo::result(test_info))
    }

    /// Returns true if and only if the test is disabled and will be reported in
    /// the XML report.
    #[inline]
    pub unsafe fn TestReportableDisabled(test_info: *const TestInfo) -> bool {
        TestInfo::is_reportable(test_info) && (*test_info).is_disabled_
    }

    /// Returns true if and only if test is disabled.
    #[inline]
    pub unsafe fn TestDisabled(test_info: *const TestInfo) -> bool { (*test_info).is_disabled_ }

    /// Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn TestReportable(test_info: *const TestInfo) -> bool { TestInfo::is_reportable(test_info) }

    /// Returns true if the given test should run.
    #[inline]
    pub unsafe fn ShouldRunTest(test_info: *const TestInfo) -> bool { TestInfo::should_run(test_info) }
}

/// An Environment object is capable of setting up and tearing down an
/// environment.  You should subclass this to define your own
/// environment(s).
///
/// An Environment object does the set-up and tear-down in virtual
/// methods SetUp() and TearDown() instead of the constructor and the
/// destructor, as:
///
///   1. You cannot safely throw from a destructor.  This is a problem
///      as in some cases Google Test is used where exceptions are enabled, and
///      we may want to implement ASSERT_* using exceptions where they are
///      available.
///   2. You cannot use ASSERT_* directly in a constructor or
///      destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_vtable {
    pub destroy: unsafe fn(*mut Environment),
    pub delete: unsafe fn(*mut Environment),
    pub SetUp: unsafe fn(*mut Environment),
    pub TearDown: unsafe fn(*mut Environment),
    pub Setup: unsafe fn(*mut Environment) -> *mut Environment_Setup_should_be_spelled_SetUp,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment {
    pub vptr: *const rt::Table,
}

pub static Environment_VTABLE: rt::Const<(rt::VTable<Environment_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Environment_vtable {
        destroy: Environment::dtor,
        delete: |p0| unsafe {
            Environment::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: Environment::SetUp,
        TearDown: Environment::TearDown,
        Setup: Environment::Setup,
    },
},));

impl Environment {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const Environment_VTABLE.0.0.slots as *const rt::Table } }

    /// The d'tor is virtual as we need to subclass Environment.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Override this to define how to set up the environment.
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {}

    /// Override this to define how to tear down the environment.
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {}
}

/// If you see an error about overriding the following function or
/// about it being private, you have mis-spelled SetUp() as Setup().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_Setup_should_be_spelled_SetUp {
    pub _empty: u8,
}

impl Environment {
    #[inline]
    pub unsafe fn Setup(this: *mut Self) -> *mut Environment_Setup_should_be_spelled_SetUp {
        std::ptr::null_mut::<Environment_Setup_should_be_spelled_SetUp>()
    }
}

/// The interface for tracing execution of tests. The methods are organized in
/// the order the corresponding events are fired.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListener_vtable {
    pub destroy: unsafe fn(*mut TestEventListener),
    pub delete: unsafe fn(*mut TestEventListener),
    pub OnTestProgramStart: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut TestEventListener, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut TestEventListener, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut TestEventListener, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut TestEventListener, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut TestEventListener, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut TestEventListener, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut TestEventListener, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut TestEventListener, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut TestEventListener, *const UnitTest),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListener {
    pub vptr: *const rt::Table,
}

pub static TestEventListener_VTABLE: rt::Const<(rt::VTable<TestEventListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestEventListener_vtable {
            destroy: TestEventListener::dtor,
            delete: |p0| unsafe {
                TestEventListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: |p0, p1| rt::pure_virtual(),
            OnTestIterationStart: |p0, p1, p2| rt::pure_virtual(),
            OnEnvironmentsSetUpStart: |p0, p1| rt::pure_virtual(),
            OnEnvironmentsSetUpEnd: |p0, p1| rt::pure_virtual(),
            OnTestSuiteStart: TestEventListener::OnTestSuiteStart,
            OnTestCaseStart: TestEventListener::OnTestCaseStart,
            OnTestStart: |p0, p1| rt::pure_virtual(),
            OnTestDisabled: TestEventListener::OnTestDisabled,
            OnTestPartResult: |p0, p1| rt::pure_virtual(),
            OnTestEnd: |p0, p1| rt::pure_virtual(),
            OnTestSuiteEnd: TestEventListener::OnTestSuiteEnd,
            OnTestCaseEnd: TestEventListener::OnTestCaseEnd,
            OnEnvironmentsTearDownStart: |p0, p1| rt::pure_virtual(),
            OnEnvironmentsTearDownEnd: |p0, p1| rt::pure_virtual(),
            OnTestIterationEnd: |p0, p1, p2| rt::pure_virtual(),
            OnTestProgramEnd: |p0, p1| rt::pure_virtual(),
        },
    },));

impl TestEventListener {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const TestEventListener_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Fired before the test suite starts.
    #[inline]
    pub unsafe fn OnTestSuiteStart(this: *mut Self, p1: *const TestSuite) {}

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn OnTestCaseStart(this: *mut Self, p1: *const TestSuite) {}

    /// Fired when a test is disabled
    #[inline]
    pub unsafe fn OnTestDisabled(this: *mut Self, p1: *const TestInfo) {}

    /// Fired after the test suite ends.
    #[inline]
    pub unsafe fn OnTestSuiteEnd(this: *mut Self, p1: *const TestSuite) {}

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn OnTestCaseEnd(this: *mut Self, p1: *const TestSuite) {}
}

/// The convenience class for users who need to override just one or two
/// methods and are not concerned that a possible change to a signature of
/// the methods they override will not be caught during the build.  For
/// comments about each method please see the definition of TestEventListener
/// above.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyTestEventListener {
    pub base: TestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyTestEventListener_vtable {
    pub destroy: unsafe fn(*mut EmptyTestEventListener),
    pub delete: unsafe fn(*mut EmptyTestEventListener),
    pub OnTestProgramStart: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut EmptyTestEventListener, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut EmptyTestEventListener, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut EmptyTestEventListener, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut EmptyTestEventListener, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut EmptyTestEventListener, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut EmptyTestEventListener, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut EmptyTestEventListener, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut EmptyTestEventListener, *const UnitTest),
}

pub static EmptyTestEventListener_VTABLE: rt::Const<(rt::VTable<EmptyTestEventListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyTestEventListener_vtable {
            destroy: EmptyTestEventListener::dtor,
            delete: |p0| unsafe {
                EmptyTestEventListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: EmptyTestEventListener::OnTestProgramStart,
            OnTestIterationStart: EmptyTestEventListener::OnTestIterationStart,
            OnEnvironmentsSetUpStart: EmptyTestEventListener::OnEnvironmentsSetUpStart,
            OnEnvironmentsSetUpEnd: EmptyTestEventListener::OnEnvironmentsSetUpEnd,
            OnTestSuiteStart: EmptyTestEventListener::OnTestSuiteStart,
            OnTestCaseStart: EmptyTestEventListener::OnTestCaseStart,
            OnTestStart: EmptyTestEventListener::OnTestStart,
            OnTestDisabled: EmptyTestEventListener::OnTestDisabled,
            OnTestPartResult: EmptyTestEventListener::OnTestPartResult,
            OnTestEnd: EmptyTestEventListener::OnTestEnd,
            OnTestSuiteEnd: EmptyTestEventListener::OnTestSuiteEnd,
            OnTestCaseEnd: EmptyTestEventListener::OnTestCaseEnd,
            OnEnvironmentsTearDownStart: EmptyTestEventListener::OnEnvironmentsTearDownStart,
            OnEnvironmentsTearDownEnd: EmptyTestEventListener::OnEnvironmentsTearDownEnd,
            OnTestIterationEnd: EmptyTestEventListener::OnTestIterationEnd,
            OnTestProgramEnd: EmptyTestEventListener::OnTestProgramEnd,
        },
    },));

impl EmptyTestEventListener {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestEventListener::new() };
        this.base.vptr = &raw const EmptyTestEventListener_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestEventListener::dtor(this as *mut TestEventListener); }

    #[inline]
    pub unsafe fn OnTestProgramStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestIterationStart(this: *mut Self, p1: *const UnitTest, p2: i32) {}

    #[inline]
    pub unsafe fn OnEnvironmentsSetUpStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnEnvironmentsSetUpEnd(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestSuiteStart(this: *mut Self, p1: *const TestSuite) {}

    //  Legacy API is deprecated but still available

    #[inline]
    pub unsafe fn OnTestCaseStart(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnTestStart(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn OnTestDisabled(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn OnTestPartResult(this: *mut Self, p1: *const TestPartResult) {}

    #[inline]
    pub unsafe fn OnTestEnd(this: *mut Self, p1: *const TestInfo) {}

    #[inline]
    pub unsafe fn OnTestSuiteEnd(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnTestCaseEnd(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnEnvironmentsTearDownStart(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnEnvironmentsTearDownEnd(this: *mut Self, p1: *const UnitTest) {}

    #[inline]
    pub unsafe fn OnTestIterationEnd(this: *mut Self, p1: *const UnitTest, p2: i32) {}

    #[inline]
    pub unsafe fn OnTestProgramEnd(this: *mut Self, p1: *const UnitTest) {}
}

/// TestEventListeners lets users add listeners to track events in Google Test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListeners {
    /// The actual list of listeners.
    pub repeater_: *mut TestEventRepeater,
    /// Listener responsible for the standard result output.
    pub default_result_printer_: *mut TestEventListener,
    /// Listener responsible for the creation of the XML output file.
    pub default_xml_generator_: *mut TestEventListener,
}

/// A UnitTest consists of a vector of TestSuites.
///
/// This is a singleton class.  The only instance of UnitTest is
/// created when UnitTest::GetInstance() is first called.  This
/// instance is never deleted.
///
/// UnitTest is not copyable.
///
/// This class is thread-safe as long as the methods are called
/// according to their specification.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTest_vtable {
    pub destroy: unsafe fn(*mut UnitTest),
    pub delete: unsafe fn(*mut UnitTest),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnitTest {
    pub vptr: *const rt::Table,
    /// Protects mutable state in *impl_.  This is mutable as some const
    /// methods need to lock it too.
    pub mutex_: Mutex,
    /// Opaque implementation object.  This field is never changed once
    /// the object is constructed.  We don't mark it as const here, as
    /// doing so will cause a warning in the constructor of UnitTest.
    /// Mutable state in *impl_ is protected by mutex_.
    pub impl_: *mut UnitTestImpl,
}

impl rt::Destroy for UnitTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnitTest) { UnitTest::dtor(this) }
}

pub static UnitTest_VTABLE: rt::Const<(rt::VTable<UnitTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnitTest_vtable {
        destroy: UnitTest::dtor,
        delete: |p0| unsafe {
            UnitTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl UnitTest {
    /// Accessors for the implementation object.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut UnitTestImpl { (*this).impl_ }

    #[inline]
    pub unsafe fn impl__const(this: *const Self) -> *const UnitTestImpl { (*this).impl_ }
}

/// A convenient wrapper for adding an environment for the test
/// program.
///
/// You should call this before RUN_ALL_TESTS() is called, probably in
/// main().  If you use gtest_main, you need to call this before main()
/// starts for it to take effect.  For example, you can define a global
/// variable like this:
///
///   testing::Environment* const foo_env =
///       testing::AddGlobalTestEnvironment(new FooEnvironment);
///
/// However, we strongly recommend you to write your own main() and
/// call AddGlobalTestEnvironment() there, as relying on initialization
/// of global variables makes the code harder to read and may cause
/// problems when you register multiple environments from different
/// translation units and the environments have dependencies among them
/// (remember that the compiler doesn't guarantee the order in which
/// global variables from different translation units are initialized).
#[inline]
pub unsafe fn AddGlobalTestEnvironment(env: *mut Environment) -> *mut Environment {
    UnitTest::AddEnvironment(UnitTest::GetInstance(), env)
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperEQ. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_* in a tight loop.
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_72939<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut U,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut U>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_403c5::<U, *const *mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1379_d91dd<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T2,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_2a659::<T1, T2>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_2a659::<T2, T1>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_void_ptr_ref_1379_1d4cb<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_bool_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const bool,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_bool_ref::<bool>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_bool_ref::<bool>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr_i8_array_ref_string_ref_1379<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string<i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i8_array_ref_string_ref_465::<N>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_string_ref::<[i8; N]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1379<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string_view<i8, char_traits_i8>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i8_array_ref_T_465::<N, basic_string_view<i8, char_traits_i8>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_string_view_ref::<[i8; N]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_7c5ed<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *const T,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_1868b::<T, *const T>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_1868b::<T, *const T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_16eff<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *mut U,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_1868b::<T, *mut U>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_403c5::<U, *const *const T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1379_2eb41<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_1868b::<T, *mut rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*const T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_21941(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_e151d::<u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_e151d::<u8>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_f29ab<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const U,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *const U>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_1868b::<U, *mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_void_ptr_ref_1379_5d37b<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *const rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_82807::<*mut T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_759f3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_96d0f::<T>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_66ecf::<
                    T,
                    *const BasicCrossThreadPersistent<DerivedGCed, T>,
                >(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_137a3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicCrossThreadPersistent<GCed, T>,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_66ecf::<T, *const BasicCrossThreadPersistent<GCed, T>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_66ecf::<T, *const BasicCrossThreadPersistent<GCed, T>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_644bb<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember<GCed, T, U>,
    rhs: *const BasicCrossThreadPersistent<GCed, V>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_7fbcb::<
            GCed,
            T,
            U,
            *const BasicCrossThreadPersistent<GCed, V>,
        >(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_66ecf::<V, *const BasicMember<GCed, T, U>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_d0249<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember<GCed, T, U>,
    rhs: *const BasicPersistent<GCed, V>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_7fbcb::<GCed, T, U, *const BasicPersistent<GCed, V>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_dee53::<V, *const BasicMember<GCed, T, U>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_449e3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<DerivedGCed, T>,
    rhs: *const BasicPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_5e549::<T>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_dee53::<T, *const BasicPersistent<DerivedGCed, T>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_4616d<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<GCed, T>,
    rhs: *const BasicPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_dee53::<T, *const BasicPersistent<GCed, T>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_dee53::<T, *const BasicPersistent<GCed, T>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref_<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const *mut T,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_2a659::<SentinelPointer, *mut T>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, SentinelPointer>(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_SentinelPointer_ref_T_1379_9dafd<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_2a659::<SentinelPointer, BasicCrossThreadPersistent<GCed, T>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_66ecf::<T, SentinelPointer>(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_SentinelPointer_ref_T_1379_0e791<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const BasicPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_2a659::<SentinelPointer, BasicPersistent<GCed, T>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_dee53::<T, SentinelPointer>(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_f64_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const f64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_f64_ref::<f64>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_ref::<f64>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_f64_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_f64_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<f64>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_f64_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_f64_ref::<usize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_ref::<f64>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_f32_f32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f32,
    rhs: *const f32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_f32_f32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f32_f32(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<i8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_i8_ref_T_465_f8613::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const isize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<isize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr_i32_ref_T_1379(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_i32_ref::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_d99df::<i32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_isize_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<isize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_6d179(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const isize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<isize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<isize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_4f3f5<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_array_b7f31<u8, N>,
    rhs: *const __Cr_array_b7f31<u8, N>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_44de3::<N>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_44de3::<N>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_nullopt_t_optional_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const __Cr_optional_15d95<f64>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_nullopt_t_ref::<__Cr_optional_15d95<f64>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_optional_f64_nullopt_t(t_2.p(), rhs, *lhs);
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1379_6289d<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const BasicPersistent<GCed, T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<BasicPersistent<GCed, T>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_dee53::<T, *const *mut rt::c_void>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1379_0965b<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const __Cr_unique_ptr_3dab3<T, destroyer>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<__Cr_unique_ptr_3dab3<T, destroyer>>(
            t_1.p(),
            lhs,
            rhs,
        );
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_T_mutrtcvoid_ref_465::<T, destroyer>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_46ce9<T2: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_optional_15d95<T2>,
    rhs: *const T2,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_d78c5::<T2, *const T2>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_2a659::<T2, __Cr_optional_15d95<T2>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQFailure_string_ref<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const [i8; N],
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_string_ref::<[i8; N]>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i8_array_ref_string_ref_465::<N>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1379_9c1bd<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_unique_ptr_3dab3<T, U>,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_T_mutrtcvoid_ref_465::<T, U>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<__Cr_unique_ptr_3dab3<T, U>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQFailure_u8_array_ref<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; N],
    rhs: *const *const u8,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u8_array_ref::<N, *const u8>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_u8_ptr_ref_T_465_15985::<[u8; N]>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_ref::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_u32_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_u32_ref::<usize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_ref::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_usize_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const f64,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_usize_ref::<f64>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_ref::<usize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_usize_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_usize_ref::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_ref::<usize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_usize_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const usize,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_usize_ref::<usize>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_ref::<usize>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_c699b(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_d99df::<u32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_d99df::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr_T_i32_ref_1379(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const i32,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_d99df::<i32>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_ref::<u32>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_7d8c7(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flags<u32>,
    rhs: *const Flags<u32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_1f887(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_1f887(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_31bff<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StrongAlias<T, u32>,
    rhs: *const StrongAlias<T, u32>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_fae6f::<T>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_fae6f::<T>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_ad11f<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const internal_Tagged_c3d49<T>,
    rhs: *const internal_Tagged_c3d49<U>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_T_T_465_22d15::<T, internal_Tagged_c3d49<U>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_22d15::<U, internal_Tagged_c3d49<T>>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQFailure_Tagged_Object_ref<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Object,
    rhs: *const internal_Tagged_c3d49<T>,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        FormatForComparisonFailureMessage_Tagged_Object_ref::<internal_Tagged_c3d49<T>>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_22d15::<T, Tagged_Object>(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_i8_ptr_i8_ptr_void_ptr_ref_T_1379<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut T,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut T>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut rt::c_void>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_void_ptr_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut rt::c_void>(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut rt::c_void>(
                    t_2.p(),
                    rhs,
                    lhs,
                );
                t_2.live()
            },
            false,
        );
    }
}

/// The helper function for {ASSERT|EXPECT}_EQ.
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_48c4d<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut T,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_72939::<T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1396_a60f3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    if (*lhs).is_null() {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1379_d91dd::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_void_ptr_ref_1396_0eaa9<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut rt::c_void,
) {
    if *lhs as *mut rt::c_void == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_void_ptr_ref_1379_1d4cb::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_bool_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const bool,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_bool_bool(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr_i8_array_ref_string_ref_1396<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string<i8>,
) {
    if op_eq_i8_char_traits_i8_allocator_i8(rhs, lhs as *const i8) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr_i8_array_ref_string_ref_1379::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1396<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [i8; N],
    rhs: *const basic_string_view<i8, char_traits_i8>,
) {
    if op_eq_i8_char_traits_i8_1(*rhs, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(lhs as *const i8))
    {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1379::<N>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_bb1e5<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *const T,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_7c5ed::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_edb79<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *mut T,
) {
    if *lhs == *rhs as *const T {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_16eff::<T, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1396_81d1d<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *const T,
    rhs: *const *mut rt::c_void,
) {
    if (*lhs).is_null() {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1379_2eb41::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_b0687(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_21941(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_DerivedGCed_ptr_ref<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *mut U,
) {
    if *lhs as *mut U == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_72939::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_8558b<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const U,
) {
    if *lhs as *const U == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_f29ab::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_void_ptr_ref_1396_80ea3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut T,
    rhs: *const *const rt::c_void,
) {
    if *lhs as *const rt::c_void == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_void_ptr_ref_1379_5d37b::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_a85c5(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u8,
    rhs: *const u8,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<u8, u8>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_12079<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicCrossThreadPersistent<DerivedGCed, T>,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    if BasicCrossThreadPersistent::<DerivedGCed, T>::to_DerivedGCed_ptr(lhs) as *mut GCed
        == BasicCrossThreadPersistent::<GCed, T>::to_GCed_ptr(rhs)
    {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_759f3::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_17e29<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicCrossThreadPersistent<GCed, T>,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    if BasicCrossThreadPersistent::<GCed, T>::to_GCed_ptr(lhs)
        == BasicCrossThreadPersistent::<GCed, T>::to_GCed_ptr(rhs)
    {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_137a3::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_797a9<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember<GCed, T, U>,
    rhs: *const BasicCrossThreadPersistent<GCed, V>,
) {
    if <BasicMember<GCed, T, U>>::to_GCed_ptr(lhs) == BasicCrossThreadPersistent::<GCed, V>::to_GCed_ptr(rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_644bb::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_8ee61<T: Copy, U: Copy, V: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicMember<GCed, T, U>,
    rhs: *const BasicPersistent<GCed, V>,
) {
    if op_eq_325::<T, U, V>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_d0249::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_051f3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<DerivedGCed, T>,
    rhs: *const BasicPersistent<GCed, T>,
) {
    if internal_op_eq_T_T_275_42e99::<T>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_449e3::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_262bb<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const BasicPersistent<GCed, T>,
    rhs: *const BasicPersistent<GCed, T>,
) {
    if internal_op_eq_T_T_275_7cc17::<T, T>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_4616d::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref_<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const *mut T,
) {
    if (*lhs).internal_to_GCed_ptr_const_25_c5b67::<T>() == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref_::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_SentinelPointer_ref_T_1396_6bc67<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const BasicCrossThreadPersistent<GCed, T>,
) {
    if (*lhs).internal_to_GCed_ptr_const_25_c5b67::<GCed>() == BasicCrossThreadPersistent::<GCed, T>::to_GCed_ptr(rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_SentinelPointer_ref_T_1379_9dafd::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_SentinelPointer_ref_T_1396_b803f<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const SentinelPointer,
    rhs: *const BasicPersistent<GCed, T>,
) {
    if (*lhs).internal_to_GCed_ptr_const_25_c5b67::<GCed>() == BasicPersistent::<GCed, T>::to_GCed_ptr(rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_SentinelPointer_ref_T_1379_0e791::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_f64_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const f64,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_f64_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_f64_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const i32,
) {
    if *lhs == *rhs as f64 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_f64_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_f64_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f64,
    rhs: *const usize,
) {
    if *lhs == *rhs as f64 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_f64_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_f32_f32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const f32,
    rhs: *const f32,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_f32_f32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_i8(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i8,
) {
    if *lhs == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i32_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const isize,
) {
    if *lhs as isize == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i32_isize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr_i32_ref_T_1396(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const u32,
) {
    if *lhs == *rhs as i32 {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr_i32_ref_T_1379(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_isize_i32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const i32,
) {
    if *lhs == *rhs as isize {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_isize_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_85e77(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const isize,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_6d179(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_47bed<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __wrap_iter<*const T>,
    rhs: *const __wrap_iter<*const T>,
) {
    if __Cr_op_eq_T_T_1f82b::<T>(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<__wrap_iter<*const T>, __wrap_iter<*const T>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_d426b<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __wrap_iter<*mut T>,
    rhs: *const __wrap_iter<*mut T>,
) {
    if __Cr_op_eq_T_T_bc68b::<T>(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<__wrap_iter<*mut T>, __wrap_iter<*mut T>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_283bf<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_array_b7f31<u8, N>,
    rhs: *const __Cr_array_b7f31<u8, N>,
) {
    if op_eq::<u8, N>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_4f3f5::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_nullopt_t_optional_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const __Cr_optional_15d95<f64>,
) {
    if __Cr_op_eq_T_nullopt_t_129_c3e91::<f64>(*rhs, *lhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_nullopt_t_optional_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1396_d31d3<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const BasicPersistent<GCed, T>,
) {
    if BasicPersistent::<GCed, T>::to_GCed_ptr(rhs).is_null() {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1379_6289d::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1396_30499<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const __Cr_unique_ptr_3dab3<T, destroyer>,
) {
    if crate::lib::__memory::unique_ptr::op_eq::<T, destroyer>(*rhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1379_0965b::<T>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_d38f5<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const reverse_iterator<*mut T>,
    rhs: *const reverse_iterator<*mut T>,
) {
    if __Cr_op_eq_T_T_198_12cd5::<T>(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<reverse_iterator<*mut T>, reverse_iterator<*mut T>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQ_string_ref<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const basic_string<i8>,
    rhs: *const [i8; N],
) {
    if op_eq_i8_char_traits_i8_allocator_i8(lhs, rhs as *const i8) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_string_ref::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1396_f5a5d<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const __Cr_unique_ptr_3dab3<T, U>,
    rhs: *const *mut rt::c_void,
) {
    if crate::lib::__memory::unique_ptr::op_eq::<T, U>(*lhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1379_9c1bd::<T, U>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQ_u8_array_ref<const N: usize>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const [u8; N],
    rhs: *const *const u8,
) {
    if lhs as *const u8 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u8_array_ref::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_u32_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const usize,
) {
    if *lhs as usize == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_u32_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_usize_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const f64,
) {
    if *lhs as f64 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_usize_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_usize_u32(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const u32,
) {
    if *lhs == *rhs as usize {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_usize_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_usize_usize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const usize,
    rhs: *const usize,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_usize_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_f75f5(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const i32,
    rhs: *const i32,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<i32, i32>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_c61fb<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Local<T>,
    rhs: *const Local<U>,
) {
    if Local::<T>::op_eq::<U>(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<Local<T>, Local<U>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_46c29(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const u32,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_c699b(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQ_Local_Object_ref<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TracedReference<T>,
    rhs: *const Local<Object>,
) {
    if op_eq_Object((*lhs).base.base, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<TracedReference<T>, Local<Object>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_000db<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TracedReference<T>,
    rhs: *const TracedReference<U>,
) {
    if crate::include::v8_traced_handle::op_eq((*lhs).base.base, rhs as *const TracedReferenceBase) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<TracedReference<T>, TracedReference<U>>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr_T_i32_ref_1396(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const u32,
    rhs: *const i32,
) {
    if *lhs as i32 == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr_T_i32_ref_1379(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_c4ad9(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Flags<u32>,
    rhs: *const Flags<u32>,
) {
    if (*lhs).base_op_eq_T_const_3938b(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_7d8c7(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_8f9b1<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const StrongAlias<T, u32>,
    rhs: *const StrongAlias<T, u32>,
) {
    if base_op_eq_T_T_53011::<T>(*lhs, *rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_31bff::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TimeDelta,
    rhs: *const TimeDelta,
) {
    if (*lhs).op_eq(*rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<TimeDelta, TimeDelta>(
        ret,
        lhs_expression,
        rhs_expression,
        lhs,
        rhs,
    );
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_12e39<T1: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const T1,
    rhs: *const T1,
) {
    if BitVector_IteratorBase::op_eq(lhs as *const BitVector_IteratorBase, rhs as *const BitVector_IteratorBase) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<T1, T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_5dccd<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const internal_Tagged_c3d49<T>,
    rhs: *const internal_Tagged_c3d49<U>,
) {
    if (*lhs).base.base.op_eq::<1>((*rhs).base.base) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_ad11f::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperEQ_Tagged_Object_ref<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Tagged_Object,
    rhs: *const internal_Tagged_c3d49<T>,
) {
    if (*lhs).base.op_eq::<1>((*rhs).base.base) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Tagged_Object_ref::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_const_iterator_ref<const N: usize, const M: usize, T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const KnaMap_const_iterator<i32, i32, N, M, T>,
    rhs: *const KnaMap_const_iterator<i32, i32, N, M, T>,
) {
    if KnaMap_const_iterator::<i32, i32, N, M, T>::op_eq(lhs, rhs) {
        AssertionSuccess(ret);
        return;
    }
    internal_CmpHelperEQFailure_i8_ptr_i8_ptr_T_T_1379_e1967::<
        KnaMap_const_iterator<i32, i32, N, M, T>,
        KnaMap_const_iterator<i32, i32, N, M, T>,
    >(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_i8_ptr_i8_ptr_void_ptr_ref_T_1396<T: Copy>(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut T,
) {
    if *lhs == *rhs as *mut rt::c_void {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_i8_ptr_i8_ptr_void_ptr_ref_T_1379::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_void_ptr_void_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const *mut rt::c_void,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_void_ptr_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqHelper {
    pub _empty: u8,
}

impl EqHelper {
    /// This templatized version is for the general case.
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut T,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_48c4d::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut rt::c_void,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1396_a60f3::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3e249<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut rt::c_void,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_void_ptr_ref_1396_0eaa9::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Compare_i8_ptr_i8_ptr_i8_array_ref_string_ref_1415<const N: usize>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [i8; N],
        rhs: *const basic_string<i8>,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr_i8_array_ref_string_ref_1396::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Compare_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1415<const N: usize>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [i8; N],
        rhs: *const basic_string_view<i8, char_traits_i8>,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr_i8_array_ref_string_view_ref_1396::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_1ea39<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const T,
        rhs: *const *mut T,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_edb79::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_64b7f<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const T,
        rhs: *const *const T,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_bb1e5::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2fffd<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *const T,
        rhs: *const *mut rt::c_void,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1396_81d1d::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_d2f41(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const u8,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_b0687(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_DerivedGCed_ptr_ref<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *mut U,
    ) {
        CmpHelperEQ_DerivedGCed_ptr_ref::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_e4c5b<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *const U,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_8558b::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_void_ptr_ref_1415_3f9ad<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut T,
        rhs: *const *const rt::c_void,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_void_ptr_ref_1396_80ea3::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u8,
        rhs: *const u8,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_a85c5(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_93b4b<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicCrossThreadPersistent<DerivedGCed, T>,
        rhs: *const BasicCrossThreadPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_12079::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_0b3e9<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicCrossThreadPersistent<GCed, T>,
        rhs: *const BasicCrossThreadPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_17e29::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_21999<T: Copy, U: Copy, V: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicMember<GCed, T, U>,
        rhs: *const BasicCrossThreadPersistent<GCed, V>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_797a9::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_c9427<T: Copy, U: Copy, V: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicMember<GCed, T, U>,
        rhs: *const BasicPersistent<GCed, V>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_8ee61::<T, U, V>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_bcdd1<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicPersistent<DerivedGCed, T>,
        rhs: *const BasicPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_051f3::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_d1f51<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const BasicPersistent<GCed, T>,
        rhs: *const BasicPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_262bb::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref_<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const *mut T,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr_SentinelPointer_ref_GCed_ptr_ref_::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_SentinelPointer_ref_T_1415_09727<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const BasicCrossThreadPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_SentinelPointer_ref_T_1396_6bc67::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_SentinelPointer_ref_T_1415_65d6f<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const SentinelPointer,
        rhs: *const BasicPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_SentinelPointer_ref_T_1396_b803f::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_i32_ref(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const u32,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr_i32_ref_T_1396(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_e8add<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __wrap_iter<*const T>,
        rhs: *const __wrap_iter<*const T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_47bed::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_bea55<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __wrap_iter<*mut T>,
        rhs: *const __wrap_iter<*mut T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_d426b::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_ed5bb<const N: usize>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_array_b7f31<u8, N>,
        rhs: *const __Cr_array_b7f31<u8, N>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_283bf::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_39d91<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const BasicPersistent<GCed, T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1396_d31d3::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1415_017fb<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const __Cr_unique_ptr_3dab3<T, destroyer>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1396_30499::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_2014d<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const reverse_iterator<*mut T>,
        rhs: *const reverse_iterator<*mut T>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_d38f5::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Compare_string_ref<const N: usize>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const basic_string<i8>,
        rhs: *const [i8; N],
    ) {
        CmpHelperEQ_string_ref::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_2b251<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const __Cr_unique_ptr_3dab3<T, U>,
        rhs: *const *mut rt::c_void,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1396_f5a5d::<T, U>(
            ret,
            lhs_expression,
            rhs_expression,
            lhs,
            rhs,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Compare_u8_array_ref<const N: usize>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const [u8; N],
        rhs: *const *const u8,
    ) {
        CmpHelperEQ_u8_array_ref::<N>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_b08af(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i32,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_f75f5(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_17f67<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Local<T>,
        rhs: *const Local<U>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_c61fb::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u32,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_46c29(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Compare_i8_ptr_i8_ptr_T_Local_Object_ref_1415<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TracedReference<T>,
        rhs: *const Local<Object>,
    ) {
        CmpHelperEQ_Local_Object_ref::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_f8aab<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TracedReference<T>,
        rhs: *const TracedReference<U>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_000db::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const i32,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr_T_i32_ref_1396(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_36c6f(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Flags<u32>,
        rhs: *const Flags<u32>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_c4ad9(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_1e6eb<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const StrongAlias<T, u32>,
        rhs: *const StrongAlias<T, u32>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_8f9b1::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_9ef87<T1: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const T1,
        rhs: *const T1,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_12e39::<T1>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_T_T_1415_4b4fb<T: Copy, U: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const internal_Tagged_c3d49<T>,
        rhs: *const internal_Tagged_c3d49<U>,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_5dccd::<T, U>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Compare_Tagged_Object_ref<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Tagged_Object,
        rhs: *const internal_Tagged_c3d49<T>,
    ) {
        CmpHelperEQ_Tagged_Object_ref::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_const_iterator_ref<const N: usize, const M: usize, T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const KnaMap_const_iterator<i32, i32, N, M, T>,
        rhs: *const KnaMap_const_iterator<i32, i32, N, M, T>,
    ) {
        CmpHelperEQ_const_iterator_ref::<N, M, T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_void_ptr_ref<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const *mut T,
    ) {
        CmpHelperEQ_i8_ptr_i8_ptr_void_ptr_ref_T_1396::<T>(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_267d1<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *const T,
    ) {
        // We already know that 'lhs' is a null pointer.
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_bb1e5::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            &std::ptr::null::<T>(),
            &raw const rhs,
        );
    }

    #[inline]
    pub unsafe fn internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb<T: Copy>(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut T,
    ) {
        // We already know that 'lhs' is a null pointer.
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_48c4d::<T>(
            ret,
            lhs_expression,
            rhs_expression,
            &std::ptr::null_mut::<T>(),
            &raw const rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_bool_bool(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const bool,
        rhs: *const bool,
    ) {
        CmpHelperEQ_bool_bool(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_f64_f64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f64,
        rhs: *const f64,
    ) {
        CmpHelperEQ_f64_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_f64_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f64,
        rhs: *const i32,
    ) {
        CmpHelperEQ_f64_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_f64_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f64,
        rhs: *const usize,
    ) {
        CmpHelperEQ_f64_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_f32_f32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const f32,
        rhs: *const f32,
    ) {
        CmpHelperEQ_f32_f32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn internal_Compare_i32_i8_i8_ptr_i8_ptr_i32_ref_i8_ref_1415_74cda(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i8,
    ) {
        CmpHelperEQ_i32_i8(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const i32,
    ) {
        CmpHelperEQ_i32_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_i32_isize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const i32,
        rhs: *const isize,
    ) {
        CmpHelperEQ_i32_isize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_isize_i32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const isize,
        rhs: *const i32,
    ) {
        CmpHelperEQ_isize_i32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_nullopt_t_optional_f64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const nullopt_t,
        rhs: *const __Cr_optional_15d95<f64>,
    ) {
        CmpHelperEQ_nullopt_t_optional_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const u32,
    ) {
        CmpHelperEQ_u32_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_u32_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const u32,
        rhs: *const usize,
    ) {
        CmpHelperEQ_u32_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_usize_f64(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const f64,
    ) {
        CmpHelperEQ_usize_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_usize_u32(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const u32,
    ) {
        CmpHelperEQ_usize_u32(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_usize_usize(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const usize,
        rhs: *const usize,
    ) {
        CmpHelperEQ_usize_usize(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_TimeDelta_TimeDelta(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const TimeDelta,
        rhs: *const TimeDelta,
    ) {
        CmpHelperEQ_TimeDelta_TimeDelta(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_void_ptr_void_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const *mut rt::c_void,
    ) {
        CmpHelperEQ_void_ptr_void_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    /// With this overloaded version, we allow anonymous enums to be used
    /// in {ASSERT|EXPECT}_EQ when compiled with gcc 4, as anonymous enums can be
    /// implicitly cast to intmax_t.
    ///
    /// Even though its body looks the same as the above version, we
    /// cannot merge the two, as it will make anonymous enums unhappy.
    #[inline]
    pub unsafe fn Compare(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: isize,
        rhs: isize,
    ) {
        internal_CmpHelperEQ_i8_ptr_i8_ptr_T_T_1396_85e77(
            ret,
            lhs_expression,
            rhs_expression,
            &raw const lhs,
            &raw const rhs,
        );
    }
}

/// Separate the error generating code from the code path to reduce the stack
/// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
/// when calling EXPECT_OP in a tight loop.
pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_48555<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const T,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_1868b::<T, *mut rt::c_void>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*const T>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_24f9b<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut T,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut T>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut T>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851<T1: Copy, T2: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T2,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_2a659::<T1, T2>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_2a659::<T2, T1>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_3bfab::<i32>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_i32_ref::<isize>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_020b7<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut T>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut rt::c_void>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_6840b<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *const T,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*const T>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_1868b::<T, *mut rt::c_void>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_0f2e1<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const __Cr_unique_ptr_3dab3<T, destroyer>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<__Cr_unique_ptr_3dab3<T, destroyer>>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_T_mutrtcvoid_ref_465::<T, destroyer>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_85ef3<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __Cr_unique_ptr_3dab3<T, U>,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            FormatForComparisonFailureMessage_T_mutrtcvoid_ref_465::<T, U>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<__Cr_unique_ptr_3dab3<T, U>>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_288a3<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const internal_Tagged_c3d49<T>,
    val2: *const internal_Tagged_c3d49<T>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_22d15::<T, internal_Tagged_c3d49<T>>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_22d15::<T, internal_Tagged_c3d49<T>>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_ad905<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut rt::c_void>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_mutrtcvoid_ref_T_465::<*mut T>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperOpFailure_Type_ref<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const FloatType<N>,
    val2: *const Type,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_9291d::<FloatType<N>, Type>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_Type_ref::<N>(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_1df3b<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const Slices<WordType<N>>,
    val2: *const WordType<N>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_89c81::<N>(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_9291d::<WordType<N>, Slices<WordType<N>>>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_c9643<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const WordType<N>,
    val2: *const WordType<N>,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_T_T_465_9291d::<WordType<N>, WordType<N>>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_9291d::<WordType<N>, WordType<N>>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_void_ptr_ref<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::op_shl::<5>(
                    AssertionResult::op_shl_string(
                        AssertionResult::op_shl::<12>(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::op_shl::<3>(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::op_shl::<3>(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::op_shl::<12>(
                                                    t_1.live(),
                                                    c"Expected: (".as_ptr() as *const [i8; 12],
                                                ),
                                                &raw const expr1,
                                            ),
                                            c") ".as_ptr() as *const [i8; 3],
                                        ),
                                        &raw const op,
                                    ),
                                    c" (".as_ptr() as *const [i8; 3],
                                ),
                                &raw const expr2,
                            ),
                            c"), actual: ".as_ptr() as *const [i8; 12],
                        ),
                        {
                            internal_FormatForComparisonFailureMessage_void_ptr_ref_T_465_6328f::<*mut T>(
                                t_2.p(),
                                val1,
                                val2,
                            );
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    internal_FormatForComparisonFailureMessage_T_T_465_403c5::<T, *const *mut rt::c_void>(
                        t_3.p(),
                        val2,
                        val1,
                    );
                    t_3.live()
                },
            ),
        );
    }
}

// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

/// Implements the helper function for {ASSERT|EXPECT}_NE
pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_f5f5b<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *const T,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).is_null() {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_48555::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_e55d7<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_24f9b::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_SomeObject_ptr_SomeObject_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut SomeObject,
    val2: *const *mut SomeObject,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_24f9b::<SomeObject>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as isize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_i32(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_819db<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_020b7::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *const T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_6840b::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_020b7::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_a4239<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const __Cr_unique_ptr_3dab3<T, destroyer>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !crate::lib::__memory::unique_ptr::op_eq::<T, destroyer>(*val2, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_0f2e1::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_080c5<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_mutrtcvoid_ref_T_i8_ptr_1448_020b7::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_87b83<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const __Cr_unique_ptr_3dab3<T, destroyer>,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !crate::lib::__memory::unique_ptr::op_eq::<T, destroyer>(*val1, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_85ef3::<T, destroyer>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_d62a7<T: Copy, U: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const TracedReference<T>,
    val2: *const TracedReference<U>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if op_ne((*val1).base.base, val2 as *const TracedReferenceBase) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<TracedReference<T>, TracedReference<U>>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_8530b<T1: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const T1,
    val2: *const T1,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !BitVector_IteratorBase::op_eq(val1 as *const BitVector_IteratorBase, val2 as *const BitVector_IteratorBase) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<T1, T1>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_24f9b::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_25aff<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const internal_Tagged_c3d49<T>,
    val2: *const internal_Tagged_c3d49<T>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if (*val1).base.base.op_ne::<1>((*val2).base.base) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_288a3::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn internal_CmpHelperNE_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1477_ba823<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut T,
    val2: *const *mut rt::c_void,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if !(*val1).is_null() {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_mutrtcvoid_ref_i8_ptr_1448_ad905::<T>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"!=".as_ptr(),
        );
    }
}

pub unsafe fn CmpHelperNE_const_iterator_ref<T: Copy, const N: usize, const M: usize, U: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const KnaMap_const_iterator<i32, T, N, M, U>,
    val2: *const KnaMap_const_iterator<i32, T, N, M, U>,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if KnaMap_const_iterator::<i32, T, N, M, U>::op_ne(val1, val2) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_8d851::<
            KnaMap_const_iterator<i32, T, N, M, U>,
            KnaMap_const_iterator<i32, T, N, M, U>,
        >(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_void_ptr_ref<T: Copy>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut T,
) {
    // INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.

    // Implements the helper function for {ASSERT|EXPECT}_NE
    if *val1 != *val2 as *mut rt::c_void {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_void_ptr_ref::<T>(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

/// Implements the helper function for {ASSERT|EXPECT}_LE
#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperLE_Type_ref<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const FloatType<N>,
    val2: *const Type,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if op_le(val1 as *const Type, val2) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_Type_ref::<N>(ret, expr1, expr2, val1, val2, c"<=".as_ptr());
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn CmpHelperLE<const N: usize>(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const WordType<N>,
    val2: *const WordType<N>,
) {
    // Implements the helper function for {ASSERT|EXPECT}_LE
    if op_le(val1 as *const Type, val2 as *const Type) {
        AssertionSuccess(ret);
    } else {
        internal_CmpHelperOpFailure_i8_ptr_i8_ptr_T_T_i8_ptr_1448_c9643::<N>(
            ret,
            expr1,
            expr2,
            val1,
            val2,
            c"<=".as_ptr(),
        );
    }
}

/// Helper template function for comparing floating-points.
///
/// Template parameter:
///
///   RawType: the raw floating-point type (either float or double)
///
/// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn CmpHelperFloatingPointEQ_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs_value: f64,
    rhs_value: f64,
) {
    let lhs = FloatingPoint::<f64, usize>::new(lhs_value);
    let rhs = FloatingPoint::<f64, usize>::new(rhs_value);
    if lhs.AlmostEquals_Double_ref(&raw const rhs) {
        AssertionSuccess(ret);
        return;
    }
    rt::local!(lhs_ss, stringstream);
    stringstream::ctor(lhs_ss);
    let _lhs_ss = rt::guard(lhs_ss);
    ios_base::precision_isize(rt::virtual_base::<stringstream, ios_base>(lhs_ss, -3), (15i32 + 2) as isize);
    ostream::op_shl_f64((lhs_ss as *mut u8).add(16) as *mut ostream, lhs_value);
    rt::local!(rhs_ss, stringstream);
    stringstream::ctor(rhs_ss);
    let _rhs_ss = rt::guard(rhs_ss);
    ios_base::precision_isize(rt::virtual_base::<stringstream, ios_base>(rhs_ss, -3), (15i32 + 2) as isize);
    ostream::op_shl_f64((rhs_ss as *mut u8).add(16) as *mut ostream, rhs_value);
    {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        StringStreamToString(t_1.p(), lhs_ss);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                StringStreamToString(t_2.p(), rhs_ss);
                t_2.live()
            },
            false,
        );
    }
}

/// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
/// A class that enables one to stream messages to assertion macros
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelper {
    pub data_: *mut AssertHelper_AssertHelperData,
}

impl rt::Destroy for AssertHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertHelper) { AssertHelper::dtor(this) }
}

/// We put our data in a struct so that the size of the AssertHelper class can
/// be as small as possible.  This is important because gcc is incapable of
/// re-using stack space even for temporary variables, so every EXPECT_EQ
/// reserves stack space for another AssertHelper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelper_AssertHelperData {
    pub type_: TestPartResult_Type,
    pub file: basic_string_view<i8, char_traits_i8>,
    pub line: i32,
    pub message: basic_string<i8>,
}

impl AssertHelper_AssertHelperData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        t: TestPartResult_Type,
        srcfile: basic_string_view<i8, char_traits_i8>,
        line_num: i32,
        msg: basic_string_view<i8, char_traits_i8>,
    ) {
        (*this).type_ = t;
        (*this).file = srcfile;
        (*this).line = line_num;
        <basic_string<i8>>::ctor_string_view_0(&raw mut (*this).message, msg, rt::zeroed!(allocator<i8>));
    }
}

// The pure interface class that all value-parameterized tests inherit from.
// A value-parameterized class must inherit from both ::testing::Test and
// ::testing::WithParamInterface. In most cases that just means inheriting
// from ::testing::TestWithParam, but more complicated test hierarchies
// may need to inherit from Test and WithParamInterface at different levels.
//
// This interface has support for accessing the test parameter value via
// the GetParam() method.
//
// Use it with one of the parameter generator defining functions, like Range(),
// Values(), ValuesIn(), Bool(), Combine(), and ConvertGenerator<T>().
//
// class FooTest : public ::testing::TestWithParam<int> {
//  protected:
//   FooTest() {
//     // Can use GetParam() here.
//   }
//   ~FooTest() override {
//     // Can use GetParam() here.
//   }
//   void SetUp() override {
//     // Can use GetParam() here.
//   }
//   void TearDown override {
//     // Can use GetParam() here.
//   }
// };
// TEST_P(FooTest, DoesBar) {
//   // Can use GetParam() method here.
//   Foo foo;
//   ASSERT_TRUE(foo.DoesBar(GetParam()));
// }
// INSTANTIATE_TEST_SUITE_P(OneToTenRange, FooTest, ::testing::Range(1, 10));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithParamInterface_vtable<T> {
    pub destroy: unsafe fn(*mut WithParamInterface<T>),
    pub delete: unsafe fn(*mut WithParamInterface<T>),
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithParamInterface<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

// Most value-parameterized classes can ignore the existence of
// WithParamInterface, and can just inherit from ::testing::TestWithParam.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithParam_vtable<T, U> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub SetUp: unsafe fn(*mut U),
    pub TearDown: unsafe fn(*mut U),
    pub TestBody: unsafe fn(*mut U),
    pub Setup: unsafe fn(*mut U) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

/// Causes a trace (including the given source file path and line number,
/// and the given message) to be included in every test failure message generated
/// by code in the scope of the lifetime of an instance of this class. The effect
/// is undone with the destruction of the instance.
///
/// The message argument can be anything streamable to std::ostream.
///
/// Example:
///   testing::ScopedTrace trace("file.cc", 123, "message");
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTrace {
    pub _empty: u8,
}

impl rt::Destroy for ScopedTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTrace) { ScopedTrace::dtor(this) }
}

impl ScopedTrace {
    /// Optimize for some known types.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, file: *const i8, line: i32, message: *const i8) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_1.p(),
                if !message.is_null() { message } else { c"(null)".as_ptr() },
                rt::zeroed!(allocator<i8>),
            );
            Self::PushTrace(this, file, line, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, file: *const i8, line: i32, message: *const basic_string<i8>) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_1.p(), message);
            Self::PushTrace(this, file, line, t_1.live());
        }
    }
}

/// Dynamically registers a test with the framework.
///
/// This is an advanced API only to be used when the `TEST` macros are
/// insufficient. The macros should be preferred when possible, as they avoid
/// most of the complexity of calling this function.
///
/// The `factory` argument is a factory callable (move-constructible) object or
/// function pointer that creates a new instance of the Test object. It
/// handles ownership to the caller. The signature of the callable is
/// `Fixture*()`, where `Fixture` is the test fixture class for the test. All
/// tests registered with the same `test_suite_name` must return the same
/// fixture type. This is checked at runtime.
///
/// The framework will infer the fixture class from the factory and will call
/// the `SetUpTestSuite` and `TearDownTestSuite` for it.
///
/// Must be called before `RUN_ALL_TESTS()` is invoked, otherwise behavior is
/// undefined.
///
/// Use case example:
///
/// class MyFixture : public ::testing::Test {
///  public:
///   // All of these optional, just like in regular macro usage.
///   static void SetUpTestSuite() { ... }
///   static void TearDownTestSuite() { ... }
///   void SetUp() override { ... }
///   void TearDown() override { ... }
/// };
///
/// class MyTest : public MyFixture {
///  public:
///   explicit MyTest(int data) : data_(data) {}
///   void TestBody() override { ... }
///
///  private:
///   int data_;
/// };
///
/// void RegisterMyTests(const std::vector<int>& values) {
///   for (int v : values) {
///     ::testing::RegisterTest(
///         "MyFixture", ("Test" + std::to_string(v)).c_str(), nullptr,
///         std::to_string(v).c_str(),
///         __FILE__, __LINE__,
///         // Important to use the fixture type as the return type here.
///         [=]() -> MyFixture* { return new MyTest(v); });
///   }
/// }
/// ...
/// int main(int argc, char** argv) {
///   ::testing::InitGoogleTest(&argc, argv);
///   std::vector<int> values_to_test = LoadValuesFromConfig();
///   RegisterMyTests(values_to_test);
///   ...
///   return RUN_ALL_TESTS();
/// }
///
pub unsafe fn testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_0ccb8(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut InsertSyntheticTestCase_Lambda,
) -> *mut TestInfo {
    rt::temp!(t_1, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_5, InsertSyntheticTestCase_Lambda);
    <basic_string<i8>>::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator<i8>));
    MakeAndRegisterTestInfo(
        t_1.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::ctor_string(
                t_2.p(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), file, rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        GetTypeId_FailureTest(),
        SuiteApiResolver::<FailureTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(file, line),
        SuiteApiResolver::<FailureTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(file, line),
        {
            let p_4 = rt::operator_new(size_of::<RegisterTest_FactoryImpl<InsertSyntheticTestCase_Lambda>>())
                as *mut RegisterTest_FactoryImpl<InsertSyntheticTestCase_Lambda>;
            InsertSyntheticTestCase_Lambda::ctor(t_5.p(), factory);
            RegisterTest_FactoryImpl::<InsertSyntheticTestCase_Lambda>::testing_ctor_Lambda_fdb58(p_4, t_5.live());
            p_4
        } as *mut TestFactoryBase,
    )
}

pub unsafe fn testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_47abc(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
) -> *mut TestInfo {
    rt::temp!(t_1, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_5, TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda);
    <basic_string<i8>>::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator<i8>));
    MakeAndRegisterTestInfo(
        t_1.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::ctor_string(
                t_2.p(),
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), file, rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        GetTypeId_FailureTest(),
        SuiteApiResolver::<FailureTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(file, line),
        SuiteApiResolver::<FailureTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(file, line),
        {
            let p_4 = rt::operator_new(size_of::<
                RegisterTest_FactoryImpl<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda>,
            >())
                as *mut RegisterTest_FactoryImpl<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda>;
            TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::ctor(t_5.p(), factory);
            RegisterTest_FactoryImpl::<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda>::testing_ctor_Lambda_729e2(p_4, t_5.live());
            p_4
        } as *mut TestFactoryBase,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTest_FactoryImpl<Factory> {
    pub base: TestFactoryBase,
    pub factory_: Factory,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterTest_FactoryImpl_vtable<Factory> {
    pub destroy: unsafe fn(*mut RegisterTest_FactoryImpl<Factory>),
    pub delete: unsafe fn(*mut RegisterTest_FactoryImpl<Factory>),
    pub CreateTest: unsafe fn(*mut RegisterTest_FactoryImpl<Factory>) -> *mut Test,
}

pub static testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_8d100: rt::Const<(
    rt::VTable<RegisterTest_FactoryImpl_vtable<InsertSyntheticTestCase_Lambda>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterTest_FactoryImpl_vtable::<InsertSyntheticTestCase_Lambda> {
        destroy: RegisterTest_FactoryImpl::<InsertSyntheticTestCase_Lambda>::testing_dtor_82017,
        delete: |p0| unsafe {
            RegisterTest_FactoryImpl::<InsertSyntheticTestCase_Lambda>::testing_dtor_82017(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: RegisterTest_FactoryImpl::<InsertSyntheticTestCase_Lambda>::testing_CreateTest_d5988,
    },
},));

pub static testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_f8900: rt::Const<(
    rt::VTable<RegisterTest_FactoryImpl_vtable<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda>>,
)> =
    rt::Const::new(
        (
            rt::VTable {
                offset_to_top: 0,
                type_info: std::ptr::null(),
                slots:
                    RegisterTest_FactoryImpl_vtable::<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda> {
                        destroy: RegisterTest_FactoryImpl::<
                            TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
                        >::testing_dtor_be7ec,
                        delete: |p0| unsafe {
                            RegisterTest_FactoryImpl::<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda>::testing_dtor_be7ec(p0);
                            rt::operator_delete(p0 as *mut rt::c_void);
                        },
                        CreateTest: RegisterTest_FactoryImpl::<
                            TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
                        >::testing_CreateTest_5c8cc,
                    },
            },
        ),
    );

impl RegisterTest_FactoryImpl<InsertSyntheticTestCase_Lambda> {
    #[inline]
    pub unsafe fn testing_dtor_82017(this: *mut Self) {
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_8d100.0.0.slots as *const rt::Table;
        InsertSyntheticTestCase_Lambda::dtor(&raw mut (*this).factory_);
        TestFactoryBase::dtor(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_fdb58(this: *mut Self, f: *mut InsertSyntheticTestCase_Lambda) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_8d100.0.0.slots as *const rt::Table;
        InsertSyntheticTestCase_Lambda::ctor(&raw mut (*this).factory_, f);
    }

    #[inline]
    pub unsafe fn testing_CreateTest_d5988(this: *mut Self) -> *mut Test {
        InsertSyntheticTestCase_Lambda::call(&raw const (*this).factory_) as *mut Test
    }
}

impl RegisterTest_FactoryImpl<TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda> {
    #[inline]
    pub unsafe fn testing_dtor_be7ec(this: *mut Self) {
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_f8900.0.0.slots as *const rt::Table;
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::dtor(&raw mut (*this).factory_);
        TestFactoryBase::dtor(this as *mut TestFactoryBase);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_729e2(
        this: *mut Self,
        f: *mut TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
    ) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_f8900.0.0.slots as *const rt::Table;
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::ctor(&raw mut (*this).factory_, f);
    }

    #[inline]
    pub unsafe fn testing_CreateTest_5c8cc(this: *mut Self) -> *mut Test {
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::call(&raw const (*this).factory_) as *mut Test
    }
}

#[inline]
pub unsafe fn RUN_ALL_TESTS() -> i32 { UnitTest::Run(UnitTest::GetInstance()) }
