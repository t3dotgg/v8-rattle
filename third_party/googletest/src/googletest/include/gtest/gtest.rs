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

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt_t;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::ios::ios_base;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::__optional::optional::optional_f64;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    op_eq_Frame_destroyer, op_eq_Func_destroyer, op_eq_Instance_destroyer, op_eq_Ref_destroyer, op_eq_Trap_destroyer,
    op_eq_const_string_6f57, unique_ptr_Frame_destroyer, unique_ptr_Func_destroyer, unique_ptr_GTestFlagSaver,
    unique_ptr_Instance_destroyer, unique_ptr_Ref_destroyer, unique_ptr_Trap_destroyer, unique_ptr_const_string,
};
use crate::test_::common::copies::lib::__optional::comparison::op_eq_f64;
use crate::test_::common::copies::lib::__vector::vector::{vector_TestInfo_ptr, vector_TestPartResult, vector_TestProperty};
use crate::test_::unittests::heap::base::worklist_unittest::SomeObject;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    FormatForComparisonFailureMessage_922d, FormatForComparisonFailureMessage_9cba,
    FormatForComparisonFailureMessage_ExternKind_ExternKind, FormatForComparisonFailureMessage_Instance_ptr_mutrtcvoid,
    FormatForComparisonFailureMessage_Module_ptr_mutrtcvoid, FormatForComparisonFailureMessage_Mutability_Mutability,
    FormatForComparisonFailureMessage_Ref_ptr_Ref_ptr, FormatForComparisonFailureMessage_Ref_ptr_mutrtcvoid,
    FormatForComparisonFailureMessage_SomeObject_ptr_SomeObject_ptr,
    FormatForComparisonFailureMessage_TimeDelta_TimeDelta, FormatForComparisonFailureMessage_Trap_ptr_Trap_ptr,
    FormatForComparisonFailureMessage_Trap_ptr_mutrtcvoid, FormatForComparisonFailureMessage_ValKind_ValKind,
    FormatForComparisonFailureMessage_a7a4, FormatForComparisonFailureMessage_bool_bool,
    FormatForComparisonFailureMessage_e0df, FormatForComparisonFailureMessage_f32_f32,
    FormatForComparisonFailureMessage_f64_f64, FormatForComparisonFailureMessage_f64_i32,
    FormatForComparisonFailureMessage_f64_usize, FormatForComparisonFailureMessage_fc9f,
    FormatForComparisonFailureMessage_i32_f64, FormatForComparisonFailureMessage_i32_i32,
    FormatForComparisonFailureMessage_i32_i8, FormatForComparisonFailureMessage_i32_isize,
    FormatForComparisonFailureMessage_i8_i32, FormatForComparisonFailureMessage_isize_i32,
    FormatForComparisonFailureMessage_isize_isize, FormatForComparisonFailureMessage_mutrtcvoid_0a71,
    FormatForComparisonFailureMessage_mutrtcvoid_4eaf, FormatForComparisonFailureMessage_mutrtcvoid_67fe,
    FormatForComparisonFailureMessage_mutrtcvoid_7d05, FormatForComparisonFailureMessage_mutrtcvoid_Instance_ptr,
    FormatForComparisonFailureMessage_mutrtcvoid_Module_ptr, FormatForComparisonFailureMessage_mutrtcvoid_Ref_ptr,
    FormatForComparisonFailureMessage_mutrtcvoid_Trap_ptr, FormatForComparisonFailureMessage_mutrtcvoid_f15f,
    FormatForComparisonFailureMessage_nullopt_t_optional_f64, FormatForComparisonFailureMessage_optional_f64_nullopt_t,
    FormatForComparisonFailureMessage_u32_u32, FormatForComparisonFailureMessage_u32_usize,
    FormatForComparisonFailureMessage_usize_f64, FormatForComparisonFailureMessage_usize_u32,
    FormatForComparisonFailureMessage_usize_usize, FormatForComparisonFailureMessage_void_ptr_void_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::{
    TestPartResult, TestPartResult_Type,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, Double, GetTypeId_FailureTest, SuiteApiResolver_FailureTest, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::Mutex;
use crate::third_party::googletest::src::googletest::src::gtest::{
    EqFailure, InsertSyntheticTestCase_Lambda, MakeAndRegisterTestInfo, StringStreamToString, TestEventRepeater,
    TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
};
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{AssertionFailure, AssertionSuccess};
use crate::third_party::googletest::src::googletest::src::gtest_internal::UnitTestImpl;
use crate::third_party::wasm_api::wasm::{ExternKind, Instance, Module, Mutability, Ref, Trap, ValKind};

// The upper limit for valid stack trace depths.
pub const kMaxStackTraceDepth: i32 = 100;

// The abstract class that all tests inherit from.
//
// In Google Test, a unit test program contains one or many TestSuites, and
// each TestSuite contains one or many Tests.
//
// When you define a test using the TEST macro, you don't need to
// explicitly derive from Test - the TEST macro automatically does
// this for you.
//
// The only time you derive from Test is when defining a test fixture
// to be used in a TEST_F.  For example:
//
//   class FooTest : public testing::Test {
//    protected:
//     void SetUp() override { ... }
//     void TearDown() override { ... }
//     ...
//   };
//
//   TEST_F(FooTest, Bar) { ... }
//   TEST_F(FooTest, Baz) { ... }
//
// Test is not copyable.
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
    // Sets up the stuff shared by all tests in this test suite.
    //
    // Google Test will call Foo::SetUpTestSuite() before running the first
    // test in test suite Foo.  Hence a sub-class can define its own
    // SetUpTestSuite() method to shadow the one defined in the super
    // class.
    #[inline]
    pub unsafe fn SetUpTestSuite() {}

    // Tears down the stuff shared by all tests in this test suite.
    //
    // Google Test will call Foo::TearDownTestSuite() after running the last
    // test in test suite Foo.  Hence a sub-class can define its own
    // TearDownTestSuite() method to shadow the one defined in the super
    // class.
    #[inline]
    pub unsafe fn TearDownTestSuite() {}

    #[inline]
    pub unsafe fn TearDownTestCase() {}

    #[inline]
    pub unsafe fn SetUpTestCase() {}

    pub unsafe fn SetUp_by_pointer(p0: *mut Self) { ((**(p0 as *const *const Test_vtable)).SetUp)(p0) }

    pub unsafe fn TearDown_by_pointer(p0: *mut Self) { ((**(p0 as *const *const Test_vtable)).TearDown)(p0) }

    pub unsafe fn TestBody_by_pointer(p0: *mut Self) { ((**(p0 as *const *const Test_vtable)).TestBody)(p0) }

    // Deletes self.  We deliberately pick an unusual name for this
    // internal method to avoid clashing with names used in user TESTs.
    #[inline]
    pub unsafe fn DeleteSelf_(this: *mut Self) {
        if !this.is_null() {
            ((**(this as *const *const Test_vtable)).delete)(this);
        }
    }
}

// Often a user misspells SetUp() as Setup() and spends a long time
// wondering why it is never called by Google Test.  The declaration of
// the following method is solely for catching such an error at
// compile time:
//
//   - The return type is deliberately chosen to be not void, so it
//   will be a conflict if void Setup() is declared in the user's
//   test fixture.
//
//   - This method is private, so it will be another compiler error
//   if the method is called from the user's test fixture.
//
// DO NOT OVERRIDE THIS FUNCTION.
//
// If you see an error about overriding the following function or
// about it being private, you have mis-spelled SetUp() as Setup().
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

// A copyable object representing a user specified test property which can be
// output as a key/value string pair.
//
// Don't inherit from TestProperty as its destructor is not virtual.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestProperty {
    // The key supplied by the user.
    pub key_: string,
    // The value supplied by the user.
    pub value_: string,
}

impl rt::Destroy for TestProperty {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestProperty) { TestProperty::dtor(this) }
}

impl TestProperty {
    #[inline]
    pub unsafe fn testing_ctor_TestProperty_ref_7912d(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).key_, &raw const (*p1).key_);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).value_, &raw const (*p1).value_);
    }

    #[inline]
    pub unsafe fn testing_ctor_TestProperty_ref_c1088(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).key_, &raw mut (*p1).key_);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).value_, &raw mut (*p1).value_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).value_);
        string::dtor(&raw mut (*this).key_);
    }

    // C'tor.  TestProperty does NOT have a default constructor.
    // Always use this constructor (with parameters) to create a
    // TestProperty object.
    #[inline]
    pub unsafe fn ctor_string_view(this: *mut Self, a_key: string_view, a_value: string_view) {
        string::ctor_string_view_0(&raw mut (*this).key_, a_key, rt::zeroed!(allocator_i8));
        string::ctor_string_view_0(&raw mut (*this).value_, a_value, rt::zeroed!(allocator_i8));
    }

    // Gets the user supplied key.
    #[inline]
    pub unsafe fn key(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).key_) }

    // Gets the user supplied value.
    #[inline]
    pub unsafe fn value(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).value_) }

    // Sets a new value, overriding the one supplied in the constructor.
    #[inline]
    pub unsafe fn SetValue(this: *mut Self, new_value: string_view) {
        string::op_assign_string_view_0(&raw mut (*this).value_, new_value);
    }
}

// The result of a single Test.  This includes a list of
// TestPartResults, a list of TestProperties, a count of how many
// death tests there are in the Test, and how much time it took to run
// the Test.
//
// TestResult is not copyable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResult {
    // Protects mutable state of the property vector and of owned
    // properties, whose values may be updated.
    pub test_properties_mutex_: Mutex,
    // The vector of TestPartResults
    pub test_part_results_: vector_TestPartResult,
    // The vector of TestProperties
    pub test_properties_: vector_TestProperty,
    // Running count of death tests.
    pub death_test_count_: i32,
    // The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp_: isize,
    // The elapsed time, in milliseconds.
    pub elapsed_time_: isize,
}

impl TestResult {
    // Returns true if and only if the test passed (i.e. no test part failed).
    #[inline]
    pub unsafe fn Passed(this: *const Self) -> bool { !Self::Skipped(this) && !Self::Failed(this) }

    // Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time_ }

    // Gets the time of the test case start, in ms from the start of the
    // UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp_ }

    // Sets the start time.
    #[inline]
    pub unsafe fn set_start_timestamp(this: *mut Self, start: isize) { (*this).start_timestamp_ = start; }

    // Sets the elapsed time.
    #[inline]
    pub unsafe fn set_elapsed_time(this: *mut Self, elapsed: isize) { (*this).elapsed_time_ = elapsed; }

    // Returns the death test count.
    #[inline]
    pub unsafe fn death_test_count(this: *const Self) -> i32 { (*this).death_test_count_ }

    // Increments the death test count, returning the new count.
    #[inline]
    pub unsafe fn increment_death_test_count(this: *mut Self) -> i32 {
        (*this).death_test_count_ = (*this).death_test_count_.wrapping_add(1);
        (*this).death_test_count_
    }
}

// A TestInfo object stores the following information about a test:
//
//   Test suite name
//   Test name
//   Whether the test should be run
//   A function pointer that creates the test object when invoked
//   Test result
//
// The constructor of TestInfo registers itself with the UnitTest
// singleton such that the RUN_ALL_TESTS() macro knows which tests to
// run.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestInfo {
    // These fields are immutable properties of the test.
    pub test_suite_name_: string,
    pub name_: string,
    // Name of the parameter type, or NULL if this is not a typed or a
    // type-parameterized test.
    pub type_param_: unique_ptr_const_string,
    // Text representation of the value parameter, or NULL if this is not a
    // value-parameterized test.
    pub value_param_: unique_ptr_const_string,
    pub location_: CodeLocation,
    pub fixture_class_id_: *const rt::c_void,
    pub should_run_: bool,
    pub is_disabled_: bool,
    pub matches_filter_: bool,
    // user-specified filter.
    pub is_in_another_shard_: bool,
    pub factory_: *mut TestFactoryBase,
    // This field is mutable and needs to be reset before running the
    // test for the second time.
    pub result_: TestResult,
}

impl TestInfo {
    // Returns the test suite name.
    #[inline]
    pub unsafe fn test_suite_name(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).test_suite_name_) }

    // Returns the test name.
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).name_) }

    // Returns the name of the parameter type, or NULL if this is not a typed
    // or a type-parameterized test.
    #[inline]
    pub unsafe fn type_param(this: *const Self) -> *const i8 {
        if !op_eq_const_string_6f57((*this).type_param_, std::ptr::null_mut::<rt::c_void>()) {
            return string::c_str((*this).type_param_.op_arrow());
        }
        std::ptr::null::<i8>()
    }

    // Returns the text representation of the value parameter, or NULL if this
    // is not a value-parameterized test.
    #[inline]
    pub unsafe fn value_param(this: *const Self) -> *const i8 {
        if !op_eq_const_string_6f57((*this).value_param_, std::ptr::null_mut::<rt::c_void>()) {
            return string::c_str((*this).value_param_.op_arrow());
        }
        std::ptr::null::<i8>()
    }

    // Returns the file name where this test is defined.
    #[inline]
    pub unsafe fn file(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).location_.file) }

    // Returns the line where this test is defined.
    #[inline]
    pub unsafe fn line(this: *const Self) -> i32 { (*this).location_.line }

    // Return true if this test should not be run because it's in another shard.
    #[inline]
    pub unsafe fn is_in_another_shard(this: *const Self) -> bool { (*this).is_in_another_shard_ }

    // Returns true if this test should run, that is if the test is not
    // disabled (or it is disabled but the also_run_disabled_tests flag has
    // been specified) and its full name matches the user-specified filter.
    //
    // Google Test allows the user to filter the tests by their full names.
    // The full name of a test Bar in test suite Foo is defined as
    // "Foo.Bar".  Only the tests that match the filter will run.
    //
    // A filter is a colon-separated list of glob (not regex) patterns,
    // optionally followed by a '-' and a colon-separated list of
    // negative patterns (tests to exclude).  A test is run if it
    // matches one of the positive patterns and does not match any of
    // the negative patterns.
    //
    // For example, *A*:Foo.* is a filter that matches any string that
    // contains the character 'A' or starts with "Foo.".
    #[inline]
    pub unsafe fn should_run(this: *const Self) -> bool { (*this).should_run_ }

    // Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn is_reportable(this: *const Self) -> bool {
        // The XML report includes tests matching the filter, excluding those
        // run in other shards.
        (*this).matches_filter_ && !(*this).is_in_another_shard_
    }

    // Returns the result of the test.
    #[inline]
    pub unsafe fn result(this: *const Self) -> *const TestResult { &raw const (*this).result_ }

    // Increments the number of death tests encountered in this test so
    // far.
    #[inline]
    pub unsafe fn increment_death_test_count(this: *mut Self) -> i32 {
        TestResult::increment_death_test_count(&raw mut (*this).result_)
    }

    #[inline]
    pub unsafe fn ClearTestResult(test_info: *mut Self) { TestResult::Clear(&raw mut (*test_info).result_); }
}

// A test suite, which consists of a vector of TestInfos.
//
// TestSuite is not copyable.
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
    // Name of the test suite.
    pub name_: string,
    // Name of the parameter type, or NULL if this is not a typed or a
    // type-parameterized test.
    pub type_param_: unique_ptr_const_string,
    // The vector of TestInfos in their original order.  It owns the
    // elements in the vector.
    pub test_info_list_: vector_TestInfo_ptr,
    // Provides a level of indirection for the test list to allow easy
    // shuffling and restoring the test order.  The i-th element in this
    // vector is the index of the i-th test in the shuffled test list.
    pub test_indices_: vector_i32,
    // Pointer to the function that sets up the test suite.
    pub set_up_tc_: Option<unsafe fn()>,
    // Pointer to the function that tears down the test suite.
    pub tear_down_tc_: Option<unsafe fn()>,
    // True if and only if any test in this test suite should run.
    pub should_run_: bool,
    // The start time, in milliseconds since UNIX Epoch.
    pub start_timestamp_: isize,
    // Elapsed time, in milliseconds.
    pub elapsed_time_: isize,
    // Holds test properties recorded during execution of SetUpTestSuite and
    // TearDownTestSuite.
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
    // Gets the name of the TestSuite.
    #[inline]
    pub unsafe fn name(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).name_) }

    // Returns the name of the parameter type, or NULL if this is not a
    // type-parameterized test suite.
    #[inline]
    pub unsafe fn type_param(this: *const Self) -> *const i8 {
        if !op_eq_const_string_6f57((*this).type_param_, std::ptr::null_mut::<rt::c_void>()) {
            return string::c_str((*this).type_param_.op_arrow());
        }
        std::ptr::null::<i8>()
    }

    // Returns true if any test in this test suite should run.
    #[inline]
    pub unsafe fn should_run(this: *const Self) -> bool { (*this).should_run_ }

    // Returns true if and only if the test suite passed.
    #[inline]
    pub unsafe fn Passed(this: *const Self) -> bool { !Self::Failed(this) }

    // Returns true if and only if the test suite failed.
    #[inline]
    pub unsafe fn Failed(this: *const Self) -> bool {
        Self::failed_test_count(this) > 0 || TestResult::Failed(Self::ad_hoc_test_result(this))
    }

    // Returns the elapsed time, in milliseconds.
    #[inline]
    pub unsafe fn elapsed_time(this: *const Self) -> isize { (*this).elapsed_time_ }

    // Gets the time of the test suite start, in ms from the start of the
    // UNIX epoch.
    #[inline]
    pub unsafe fn start_timestamp(this: *const Self) -> isize { (*this).start_timestamp_ }

    // Returns the TestResult that holds test properties recorded during
    // execution of SetUpTestSuite and TearDownTestSuite.
    #[inline]
    pub unsafe fn ad_hoc_test_result(this: *const Self) -> *const TestResult { &raw const (*this).ad_hoc_test_result_ }

    // Gets the (mutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list(this: *mut Self) -> *mut vector_TestInfo_ptr { &raw mut (*this).test_info_list_ }

    // Gets the (immutable) vector of TestInfos in this TestSuite.
    #[inline]
    pub unsafe fn test_info_list_const(this: *const Self) -> *const vector_TestInfo_ptr {
        &raw const (*this).test_info_list_
    }

    // Sets the should_run member.
    #[inline]
    pub unsafe fn set_should_run(this: *mut Self, should: bool) { (*this).should_run_ = should; }

    // Clears the results of all tests in the given test suite.
    #[inline]
    pub unsafe fn ClearTestSuiteResult(test_suite: *mut Self) { Self::ClearResult(test_suite); }

    // Runs SetUpTestSuite() for this TestSuite.  This wrapper is needed
    // for catching exceptions thrown from SetUpTestSuite().
    #[inline]
    pub unsafe fn RunSetUpTestSuite(this: *mut Self) {
        if !(*this).set_up_tc_.is_none() {
            rt::known((*this).set_up_tc_)();
        }
    }

    // Runs TearDownTestSuite() for this TestSuite.  This wrapper is
    // needed for catching exceptions thrown from TearDownTestSuite().
    #[inline]
    pub unsafe fn RunTearDownTestSuite(this: *mut Self) {
        if !(*this).tear_down_tc_.is_none() {
            rt::known((*this).tear_down_tc_)();
        }
    }

    // Returns true if and only if test passed.
    #[inline]
    pub unsafe fn TestPassed(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::Passed(TestInfo::result(test_info))
    }

    // Returns true if and only if test skipped.
    #[inline]
    pub unsafe fn TestSkipped(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::Skipped(TestInfo::result(test_info))
    }

    // Returns true if and only if test failed.
    #[inline]
    pub unsafe fn TestFailed(test_info: *const TestInfo) -> bool {
        TestInfo::should_run(test_info) && TestResult::Failed(TestInfo::result(test_info))
    }

    // Returns true if and only if the test is disabled and will be reported in
    // the XML report.
    #[inline]
    pub unsafe fn TestReportableDisabled(test_info: *const TestInfo) -> bool {
        TestInfo::is_reportable(test_info) && (*test_info).is_disabled_
    }

    // Returns true if and only if test is disabled.
    #[inline]
    pub unsafe fn TestDisabled(test_info: *const TestInfo) -> bool { (*test_info).is_disabled_ }

    // Returns true if and only if this test will appear in the XML report.
    #[inline]
    pub unsafe fn TestReportable(test_info: *const TestInfo) -> bool { TestInfo::is_reportable(test_info) }

    // Returns true if the given test should run.
    #[inline]
    pub unsafe fn ShouldRunTest(test_info: *const TestInfo) -> bool { TestInfo::should_run(test_info) }
}

// An Environment object is capable of setting up and tearing down an
// environment.  You should subclass this to define your own
// environment(s).
//
// An Environment object does the set-up and tear-down in virtual
// methods SetUp() and TearDown() instead of the constructor and the
// destructor, as:
//
//   1. You cannot safely throw from a destructor.  This is a problem
//      as in some cases Google Test is used where exceptions are enabled, and
//      we may want to implement ASSERT_* using exceptions where they are
//      available.
//   2. You cannot use ASSERT_* directly in a constructor or
//      destructor.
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

    // The d'tor is virtual as we need to subclass Environment.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    // Override this to define how to set up the environment.
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {}

    // Override this to define how to tear down the environment.
    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {}
}

// If you see an error about overriding the following function or
// about it being private, you have mis-spelled SetUp() as Setup().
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

// The interface for tracing execution of tests. The methods are organized in
// the order the corresponding events are fired.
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

    // Fired before the test suite starts.
    #[inline]
    pub unsafe fn OnTestSuiteStart(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnTestCaseStart(this: *mut Self, p1: *const TestSuite) {}

    // Fired when a test is disabled
    #[inline]
    pub unsafe fn OnTestDisabled(this: *mut Self, p1: *const TestInfo) {}

    // Fired after the test suite ends.
    #[inline]
    pub unsafe fn OnTestSuiteEnd(this: *mut Self, p1: *const TestSuite) {}

    #[inline]
    pub unsafe fn OnTestCaseEnd(this: *mut Self, p1: *const TestSuite) {}
}

// The convenience class for users who need to override just one or two
// methods and are not concerned that a possible change to a signature of
// the methods they override will not be caught during the build.  For
// comments about each method please see the definition of TestEventListener
// above.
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

// TestEventListeners lets users add listeners to track events in Google Test.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestEventListeners {
    // The actual list of listeners.
    pub repeater_: *mut TestEventRepeater,
    // Listener responsible for the standard result output.
    pub default_result_printer_: *mut TestEventListener,
    // Listener responsible for the creation of the XML output file.
    pub default_xml_generator_: *mut TestEventListener,
}

// A UnitTest consists of a vector of TestSuites.
//
// This is a singleton class.  The only instance of UnitTest is
// created when UnitTest::GetInstance() is first called.  This
// instance is never deleted.
//
// UnitTest is not copyable.
//
// This class is thread-safe as long as the methods are called
// according to their specification.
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
    // Protects mutable state in *impl_.  This is mutable as some const
    // methods need to lock it too.
    pub mutex_: Mutex,
    // Opaque implementation object.  This field is never changed once
    // the object is constructed.  We don't mark it as const here, as
    // doing so will cause a warning in the constructor of UnitTest.
    // Mutable state in *impl_ is protected by mutex_.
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
    // Accessors for the implementation object.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut UnitTestImpl { (*this).impl_ }

    #[inline]
    pub unsafe fn impl__const(this: *const Self) -> *const UnitTestImpl { (*this).impl_ }
}

// A convenient wrapper for adding an environment for the test
// program.
//
// You should call this before RUN_ALL_TESTS() is called, probably in
// main().  If you use gtest_main, you need to call this before main()
// starts for it to take effect.  For example, you can define a global
// variable like this:
//
//   testing::Environment* const foo_env =
//       testing::AddGlobalTestEnvironment(new FooEnvironment);
//
// However, we strongly recommend you to write your own main() and
// call AddGlobalTestEnvironment() there, as relying on initialization
// of global variables makes the code harder to read and may cause
// problems when you register multiple environments from different
// translation units and the environments have dependencies among them
// (remember that the compiler doesn't guarantee the order in which
// global variables from different translation units are initialized).
#[inline]
pub unsafe fn AddGlobalTestEnvironment(env: *mut Environment) -> *mut Environment {
    UnitTest::AddEnvironment(UnitTest::GetInstance(), env)
}

// Separate the error generating code from the code path to reduce the stack
// frame size of CmpHelperEQ. This helps reduce the overhead of some sanitizers
// when calling EXPECT_* in a tight loop.
pub unsafe fn CmpHelperEQFailure_bool_bool(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const bool,
    rhs: *const bool,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_bool_bool(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_bool_bool(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_f64_f64(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_f64(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_f64_i32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_f64(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_f64_usize(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_f64(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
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

pub unsafe fn CmpHelperEQFailure_SomeObject_ptr_SomeObject_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut SomeObject,
    rhs: *const *mut SomeObject,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_SomeObject_ptr_SomeObject_ptr(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_SomeObject_ptr_SomeObject_ptr(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_i32_i8(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i8_i32(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_i32_i32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_i32(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_i32_isize(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_isize_i32(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_isize_i32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_i32_isize(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_isize_isize(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const isize,
    rhs: *const isize,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_isize_isize(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_isize_isize(t_2.p(), rhs, lhs);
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
    rhs: *const optional_f64,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_nullopt_t_optional_f64(t_1.p(), lhs, rhs);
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

pub unsafe fn CmpHelperEQFailure_mutrtcvoid_7e6c(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Frame_destroyer,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_mutrtcvoid_4eaf(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_9cba(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_mutrtcvoid_0b86(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Instance_destroyer,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_mutrtcvoid_0a71(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_a7a4(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_mutrtcvoid_4f7e(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Ref_destroyer,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_mutrtcvoid_7d05(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_fc9f(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_mutrtcvoid_fc94(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Trap_destroyer,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_mutrtcvoid_67fe(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_e0df(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_2a46(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const unique_ptr_Trap_destroyer,
    rhs: *const *mut rt::c_void,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_e0df(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_mutrtcvoid_67fe(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_u32_u32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_u32(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_u32_usize(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_u32(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_usize_f64(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_f64_usize(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_usize_u32(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_u32_usize(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_usize_usize(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_usize_usize(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_TimeDelta_TimeDelta(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const TimeDelta,
    rhs: *const TimeDelta,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_TimeDelta_TimeDelta(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_TimeDelta_TimeDelta(t_2.p(), rhs, lhs);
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
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_void_ptr_void_ptr(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_void_ptr_void_ptr(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ExternKind_ExternKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExternKind,
    rhs: *const ExternKind,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_ExternKind_ExternKind(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ExternKind_ExternKind(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Mutability_Mutability(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Mutability,
    rhs: *const Mutability,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_Mutability_Mutability(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Mutability_Mutability(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Ref_ptr_Ref_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Ref,
    rhs: *const *mut Ref,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_Ref_ptr_Ref_ptr(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Ref_ptr_Ref_ptr(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_Trap_ptr_Trap_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Trap,
    rhs: *const *mut Trap,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_Trap_ptr_Trap_ptr(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_Trap_ptr_Trap_ptr(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

pub unsafe fn CmpHelperEQFailure_ValKind_ValKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValKind,
    rhs: *const ValKind,
) {
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
        FormatForComparisonFailureMessage_ValKind_ValKind(t_1.p(), lhs, rhs);
        EqFailure(
            ret,
            lhs_expression,
            rhs_expression,
            t_1.live(),
            {
                FormatForComparisonFailureMessage_ValKind_ValKind(t_2.p(), rhs, lhs);
                t_2.live()
            },
            false,
        );
    }
}

// The helper function for {ASSERT|EXPECT}_EQ.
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

pub unsafe fn CmpHelperEQ_SomeObject_ptr_SomeObject_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut SomeObject,
    rhs: *const *mut SomeObject,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_SomeObject_ptr_SomeObject_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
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

pub unsafe fn CmpHelperEQ_isize_isize(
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
    CmpHelperEQFailure_isize_isize(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_nullopt_t_optional_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const nullopt_t,
    rhs: *const optional_f64,
) {
    if op_eq_f64(*rhs, *lhs) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_nullopt_t_optional_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_mutrtcvoid_9699(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Frame_destroyer,
) {
    if op_eq_Frame_destroyer(*rhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_mutrtcvoid_7e6c(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_mutrtcvoid_d9e0(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Instance_destroyer,
) {
    if op_eq_Instance_destroyer(*rhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_mutrtcvoid_0b86(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_mutrtcvoid_0a6d(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Ref_destroyer,
) {
    if op_eq_Ref_destroyer(*rhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_mutrtcvoid_4f7e(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_mutrtcvoid_eb11(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut rt::c_void,
    rhs: *const unique_ptr_Trap_destroyer,
) {
    if op_eq_Trap_destroyer(*rhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_mutrtcvoid_fc94(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_c8cf(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const unique_ptr_Trap_destroyer,
    rhs: *const *mut rt::c_void,
) {
    if op_eq_Trap_destroyer(*lhs, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_2a46(ret, lhs_expression, rhs_expression, lhs, rhs);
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
    CmpHelperEQFailure_TimeDelta_TimeDelta(ret, lhs_expression, rhs_expression, lhs, rhs);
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

pub unsafe fn CmpHelperEQ_ExternKind_ExternKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ExternKind,
    rhs: *const ExternKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ExternKind_ExternKind(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Mutability_Mutability(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const Mutability,
    rhs: *const Mutability,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Mutability_Mutability(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Ref_ptr_Ref_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Ref,
    rhs: *const *mut Ref,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Ref_ptr_Ref_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_Trap_ptr_Trap_ptr(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const *mut Trap,
    rhs: *const *mut Trap,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_Trap_ptr_Trap_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
}

pub unsafe fn CmpHelperEQ_ValKind_ValKind(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs: *const ValKind,
    rhs: *const ValKind,
) {
    if *lhs == *rhs {
        AssertionSuccess(ret);
        return;
    }
    CmpHelperEQFailure_ValKind_ValKind(ret, lhs_expression, rhs_expression, lhs, rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqHelper {
    pub _empty: u8,
}

impl EqHelper {
    // This templatized version is for the general case.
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
    pub unsafe fn Compare_SomeObject_ptr_SomeObject_ptr(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut SomeObject,
        rhs: *const *mut SomeObject,
    ) {
        CmpHelperEQ_SomeObject_ptr_SomeObject_ptr(ret, lhs_expression, rhs_expression, lhs, rhs);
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
        rhs: *const optional_f64,
    ) {
        CmpHelperEQ_nullopt_t_optional_f64(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_mutrtcvoid_b469(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const unique_ptr_Frame_destroyer,
    ) {
        CmpHelperEQ_mutrtcvoid_9699(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_mutrtcvoid_59a5(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const unique_ptr_Instance_destroyer,
    ) {
        CmpHelperEQ_mutrtcvoid_d9e0(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_mutrtcvoid_f009(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const unique_ptr_Ref_destroyer,
    ) {
        CmpHelperEQ_mutrtcvoid_0a6d(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_mutrtcvoid_354b(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const *mut rt::c_void,
        rhs: *const unique_ptr_Trap_destroyer,
    ) {
        CmpHelperEQ_mutrtcvoid_eb11(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_9886(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const unique_ptr_Trap_destroyer,
        rhs: *const *mut rt::c_void,
    ) {
        CmpHelperEQ_c8cf(ret, lhs_expression, rhs_expression, lhs, rhs);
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

    #[inline]
    pub unsafe fn Compare_ExternKind_ExternKind(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ExternKind,
        rhs: *const ExternKind,
    ) {
        CmpHelperEQ_ExternKind_ExternKind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_Mutability_Mutability(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const Mutability,
        rhs: *const Mutability,
    ) {
        CmpHelperEQ_Mutability_Mutability(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    #[inline]
    pub unsafe fn Compare_ValKind_ValKind(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: *const ValKind,
        rhs: *const ValKind,
    ) {
        CmpHelperEQ_ValKind_ValKind(ret, lhs_expression, rhs_expression, lhs, rhs);
    }

    // With this overloaded version, we allow anonymous enums to be used
    // in {ASSERT|EXPECT}_EQ when compiled with gcc 4, as anonymous enums can be
    // implicitly cast to intmax_t.
    //
    // Even though its body looks the same as the above version, we
    // cannot merge the two, as it will make anonymous enums unhappy.
    #[inline]
    pub unsafe fn Compare(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        lhs: isize,
        rhs: isize,
    ) {
        CmpHelperEQ_isize_isize(ret, lhs_expression, rhs_expression, &raw const lhs, &raw const rhs);
    }

    #[inline]
    pub unsafe fn Compare_SomeObject(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut SomeObject,
    ) {
        // We already know that 'lhs' is a null pointer.
        CmpHelperEQ_SomeObject_ptr_SomeObject_ptr(
            ret,
            lhs_expression,
            rhs_expression,
            &std::ptr::null_mut::<SomeObject>(),
            &raw const rhs,
        );
    }

    #[inline]
    pub unsafe fn Compare_Ref(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut Ref,
    ) {
        // We already know that 'lhs' is a null pointer.
        CmpHelperEQ_Ref_ptr_Ref_ptr(ret, lhs_expression, rhs_expression, &std::ptr::null_mut::<Ref>(), &raw const rhs);
    }

    #[inline]
    pub unsafe fn Compare_Trap(
        ret: *mut AssertionResult,
        lhs_expression: *const i8,
        rhs_expression: *const i8,
        p3: *mut rt::c_void,
        rhs: *mut Trap,
    ) {
        // We already know that 'lhs' is a null pointer.
        CmpHelperEQ_Trap_ptr_Trap_ptr(
            ret,
            lhs_expression,
            rhs_expression,
            &std::ptr::null_mut::<Trap>(),
            &raw const rhs,
        );
    }
}

// Separate the error generating code from the code path to reduce the stack
// frame size of CmpHelperOP. This helps reduce the overhead of some sanitizers
// when calling EXPECT_OP in a tight loop.
pub unsafe fn CmpHelperOpFailure_SomeObject_ptr_SomeObject_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut SomeObject,
    val2: *const *mut SomeObject,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_SomeObject_ptr_SomeObject_ptr(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_SomeObject_ptr_SomeObject_ptr(t_3.p(), val2, val1);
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
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_isize_i32(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_i32_isize(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_ecaf(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_Frame_destroyer,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_4eaf(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_9cba(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_7f83(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_Ref_destroyer,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_7d05(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_fc9f(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_97dc(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_Trap_destroyer,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_67fe(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_e0df(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_Instance_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Instance,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_Instance_ptr(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_Instance_ptr_mutrtcvoid(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_Module_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Module,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_Module_ptr(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_Module_ptr_mutrtcvoid(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_Ref_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Ref,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_Ref_ptr(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_Ref_ptr_mutrtcvoid(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_mutrtcvoid_Trap_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Trap,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_mutrtcvoid_Trap_ptr(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_Trap_ptr_mutrtcvoid(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_bd8c(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr_Func_destroyer,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_922d(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_mutrtcvoid_f15f(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
        );
    }
}

pub unsafe fn CmpHelperOpFailure_cfa1(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr_Trap_destroyer,
    val2: *const *mut rt::c_void,
    op: *const i8,
) {
    {
        rt::temp!(t_1, AssertionResult);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        AssertionFailure(t_1.p());
        AssertionResult::ctor(
            ret,
            AssertionResult::op_shl_string(
                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_54ed0(
                    AssertionResult::op_shl_string(
                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
                            AssertionResult::op_shl_const_i8_ptr(
                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                    AssertionResult::op_shl_const_i8_ptr(
                                        AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_5b967(
                                            AssertionResult::op_shl_const_i8_ptr(
                                                AssertionResult::testing_op_shl_i8_array_i8_array_ref_196_4d33f(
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
                            FormatForComparisonFailureMessage_e0df(t_2.p(), val1, val2);
                            t_2.live()
                        },
                    ),
                    c" vs ".as_ptr() as *const [i8; 5],
                ),
                {
                    FormatForComparisonFailureMessage_mutrtcvoid_67fe(t_3.p(), val2, val1);
                    t_3.live()
                },
            ),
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
    if *val1 != *val2 {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_SomeObject_ptr_SomeObject_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_isize_i32(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const isize,
    val2: *const i32,
) {
    if *val1 != *val2 as isize {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_isize_i32(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_103f(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_Frame_destroyer,
) {
    if !op_eq_Frame_destroyer(*val2, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_ecaf(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_d92e(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_Ref_destroyer,
) {
    if !op_eq_Ref_destroyer(*val2, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_7f83(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_7b96(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const unique_ptr_Trap_destroyer,
) {
    if !op_eq_Trap_destroyer(*val2, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_97dc(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_Instance_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Instance,
) {
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_Instance_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_Module_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Module,
) {
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_Module_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_Ref_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Ref,
) {
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_Ref_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_mutrtcvoid_Trap_ptr(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const *mut rt::c_void,
    val2: *const *mut Trap,
) {
    if !(*val2).is_null() {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_mutrtcvoid_Trap_ptr(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_6542(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr_Func_destroyer,
    val2: *const *mut rt::c_void,
) {
    if !op_eq_Func_destroyer(*val1, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_bd8c(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

pub unsafe fn CmpHelperNE_99ab(
    ret: *mut AssertionResult,
    expr1: *const i8,
    expr2: *const i8,
    val1: *const unique_ptr_Trap_destroyer,
    val2: *const *mut rt::c_void,
) {
    if !op_eq_Trap_destroyer(*val1, std::ptr::null_mut::<rt::c_void>()) {
        AssertionSuccess(ret);
    } else {
        CmpHelperOpFailure_cfa1(ret, expr1, expr2, val1, val2, c"!=".as_ptr());
    }
}

// Helper template function for comparing floating-points.
//
// Template parameter:
//
//   RawType: the raw floating-point type (either float or double)
//
// INTERNAL IMPLEMENTATION - DO NOT USE IN A USER PROGRAM.
pub unsafe fn CmpHelperFloatingPointEQ_f64(
    ret: *mut AssertionResult,
    lhs_expression: *const i8,
    rhs_expression: *const i8,
    lhs_value: f64,
    rhs_value: f64,
) {
    let lhs = Double::new(lhs_value);
    let rhs = Double::new(rhs_value);
    if lhs.AlmostEquals(&raw const rhs) {
        AssertionSuccess(ret);
        return;
    }
    rt::large!(lhs_ss, stringstream);
    stringstream::ctor(lhs_ss);
    let _lhs_ss = rt::guard(lhs_ss);
    ios_base::precision_isize(rt::virtual_base::<stringstream, ios_base>(lhs_ss, -3), (15i32 + 2) as isize);
    ostream::op_shl_f64((lhs_ss as *mut u8).add(16) as *mut ostream, lhs_value);
    rt::large!(rhs_ss, stringstream);
    stringstream::ctor(rhs_ss);
    let _rhs_ss = rt::guard(rhs_ss);
    ios_base::precision_isize(rt::virtual_base::<stringstream, ios_base>(rhs_ss, -3), (15i32 + 2) as isize);
    ostream::op_shl_f64((rhs_ss as *mut u8).add(16) as *mut ostream, rhs_value);
    {
        rt::temp!(t_1, string);
        rt::temp!(t_2, string);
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

// INTERNAL IMPLEMENTATION - DO NOT USE IN USER CODE.
// A class that enables one to stream messages to assertion macros
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelper {
    pub data_: *mut AssertHelper_AssertHelperData,
}

impl rt::Destroy for AssertHelper {
    #[inline(always)]
    unsafe fn destroy(this: *mut AssertHelper) { AssertHelper::dtor(this) }
}

// We put our data in a struct so that the size of the AssertHelper class can
// be as small as possible.  This is important because gcc is incapable of
// re-using stack space even for temporary variables, so every EXPECT_EQ
// reserves stack space for another AssertHelper.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertHelper_AssertHelperData {
    pub type_: TestPartResult_Type,
    pub file: string_view,
    pub line: i32,
    pub message: string,
}

impl AssertHelper_AssertHelperData {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).message); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, t: TestPartResult_Type, srcfile: string_view, line_num: i32, msg: string_view) {
        (*this).type_ = t;
        (*this).file = srcfile;
        (*this).line = line_num;
        string::ctor_string_view_0(&raw mut (*this).message, msg, rt::zeroed!(allocator_i8));
    }
}

// Causes a trace (including the given source file path and line number,
// and the given message) to be included in every test failure message generated
// by code in the scope of the lifetime of an instance of this class. The effect
// is undone with the destruction of the instance.
//
// The message argument can be anything streamable to std::ostream.
//
// Example:
//   testing::ScopedTrace trace("file.cc", 123, "message");
//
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
    // Optimize for some known types.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, file: *const i8, line: i32, message: *const i8) {
        {
            rt::temp!(t_1, string);
            string::ctor_0(
                t_1.p(),
                if !message.is_null() { message } else { c"(null)".as_ptr() },
                rt::zeroed!(allocator_i8),
            );
            Self::PushTrace(this, file, line, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, file: *const i8, line: i32, message: *const string) {
        {
            rt::temp!(t_1, string);
            string::__Cr_ctor_string_ref_366d5(t_1.p(), message);
            Self::PushTrace(this, file, line, t_1.live());
        }
    }
}

// Dynamically registers a test with the framework.
//
// This is an advanced API only to be used when the `TEST` macros are
// insufficient. The macros should be preferred when possible, as they avoid
// most of the complexity of calling this function.
//
// The `factory` argument is a factory callable (move-constructible) object or
// function pointer that creates a new instance of the Test object. It
// handles ownership to the caller. The signature of the callable is
// `Fixture*()`, where `Fixture` is the test fixture class for the test. All
// tests registered with the same `test_suite_name` must return the same
// fixture type. This is checked at runtime.
//
// The framework will infer the fixture class from the factory and will call
// the `SetUpTestSuite` and `TearDownTestSuite` for it.
//
// Must be called before `RUN_ALL_TESTS()` is invoked, otherwise behavior is
// undefined.
//
// Use case example:
//
// class MyFixture : public ::testing::Test {
//  public:
//   // All of these optional, just like in regular macro usage.
//   static void SetUpTestSuite() { ... }
//   static void TearDownTestSuite() { ... }
//   void SetUp() override { ... }
//   void TearDown() override { ... }
// };
//
// class MyTest : public MyFixture {
//  public:
//   explicit MyTest(int data) : data_(data) {}
//   void TestBody() override { ... }
//
//  private:
//   int data_;
// };
//
// void RegisterMyTests(const std::vector<int>& values) {
//   for (int v : values) {
//     ::testing::RegisterTest(
//         "MyFixture", ("Test" + std::to_string(v)).c_str(), nullptr,
//         std::to_string(v).c_str(),
//         __FILE__, __LINE__,
//         // Important to use the fixture type as the return type here.
//         [=]() -> MyFixture* { return new MyTest(v); });
//   }
// }
// ...
// int main(int argc, char** argv) {
//   ::testing::InitGoogleTest(&argc, argv);
//   std::vector<int> values_to_test = LoadValuesFromConfig();
//   RegisterMyTests(values_to_test);
//   ...
//   return RUN_ALL_TESTS();
// }
//
pub unsafe fn testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_0ccb8(
    test_suite_name: *const i8,
    test_name: *const i8,
    type_param: *const i8,
    value_param: *const i8,
    file: *const i8,
    line: i32,
    factory: *mut InsertSyntheticTestCase_Lambda,
) -> *mut TestInfo {
    rt::temp!(t_1, string);
    rt::temp!(t_3, string);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_5, InsertSyntheticTestCase_Lambda);
    string::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator_i8));
    MakeAndRegisterTestInfo(
        t_1.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::ctor_string(
                t_2.p(),
                {
                    string::ctor_0(t_3.p(), file, rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        GetTypeId_FailureTest(),
        SuiteApiResolver_FailureTest::GetSetUpCaseOrSuite(file, line),
        SuiteApiResolver_FailureTest::GetTearDownCaseOrSuite(file, line),
        {
            let p_4 = rt::operator_new(size_of::<testing_RegisterTest_Lambda_FactoryImpl_2318_46586>())
                as *mut testing_RegisterTest_Lambda_FactoryImpl_2318_46586;
            InsertSyntheticTestCase_Lambda::ctor(t_5.p(), factory);
            testing_RegisterTest_Lambda_FactoryImpl_2318_46586::ctor(p_4, t_5.live());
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
    rt::temp!(t_1, string);
    rt::temp!(t_3, string);
    rt::temp!(t_2, CodeLocation);
    rt::temp!(t_5, TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda);
    string::ctor_0(t_1.p(), test_suite_name, rt::zeroed!(allocator_i8));
    MakeAndRegisterTestInfo(
        t_1.live(),
        test_name,
        type_param,
        value_param,
        {
            CodeLocation::ctor_string(
                t_2.p(),
                {
                    string::ctor_0(t_3.p(), file, rt::zeroed!(allocator_i8));
                    t_3.live()
                },
                line,
            );
            t_2.live()
        },
        GetTypeId_FailureTest(),
        SuiteApiResolver_FailureTest::GetSetUpCaseOrSuite(file, line),
        SuiteApiResolver_FailureTest::GetTearDownCaseOrSuite(file, line),
        {
            let p_4 = rt::operator_new(size_of::<testing_RegisterTest_Lambda_FactoryImpl_2318_570a8>())
                as *mut testing_RegisterTest_Lambda_FactoryImpl_2318_570a8;
            TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::ctor(t_5.p(), factory);
            testing_RegisterTest_Lambda_FactoryImpl_2318_570a8::ctor(p_4, t_5.live());
            p_4
        } as *mut TestFactoryBase,
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_RegisterTest_Lambda_FactoryImpl_2318_46586 {
    pub base: TestFactoryBase,
    pub factory_: InsertSyntheticTestCase_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_RegisterTest_Lambda_FactoryImpl_2318_570a8 {
    pub base: TestFactoryBase,
    pub factory_: TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_RegisterTest_Lambda_FactoryImpl_vtable_2318_0aba6 {
    pub destroy: unsafe fn(*mut testing_RegisterTest_Lambda_FactoryImpl_2318_570a8),
    pub delete: unsafe fn(*mut testing_RegisterTest_Lambda_FactoryImpl_2318_570a8),
    pub CreateTest: unsafe fn(*mut testing_RegisterTest_Lambda_FactoryImpl_2318_570a8) -> *mut Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_RegisterTest_Lambda_FactoryImpl_vtable_2318_210d4 {
    pub destroy: unsafe fn(*mut testing_RegisterTest_Lambda_FactoryImpl_2318_46586),
    pub delete: unsafe fn(*mut testing_RegisterTest_Lambda_FactoryImpl_2318_46586),
    pub CreateTest: unsafe fn(*mut testing_RegisterTest_Lambda_FactoryImpl_2318_46586) -> *mut Test,
}

pub static testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_8d100: rt::Const<(
    rt::VTable<testing_RegisterTest_Lambda_FactoryImpl_vtable_2318_210d4>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: testing_RegisterTest_Lambda_FactoryImpl_vtable_2318_210d4 {
        destroy: testing_RegisterTest_Lambda_FactoryImpl_2318_46586::dtor,
        delete: |p0| unsafe {
            testing_RegisterTest_Lambda_FactoryImpl_2318_46586::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: testing_RegisterTest_Lambda_FactoryImpl_2318_46586::CreateTest,
    },
},));

pub static testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_f8900: rt::Const<(
    rt::VTable<testing_RegisterTest_Lambda_FactoryImpl_vtable_2318_0aba6>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: testing_RegisterTest_Lambda_FactoryImpl_vtable_2318_0aba6 {
        destroy: testing_RegisterTest_Lambda_FactoryImpl_2318_570a8::dtor,
        delete: |p0| unsafe {
            testing_RegisterTest_Lambda_FactoryImpl_2318_570a8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        CreateTest: testing_RegisterTest_Lambda_FactoryImpl_2318_570a8::CreateTest,
    },
},));

impl testing_RegisterTest_Lambda_FactoryImpl_2318_46586 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_8d100.0.0.slots as *const rt::Table;
        InsertSyntheticTestCase_Lambda::dtor(&raw mut (*this).factory_);
        TestFactoryBase::dtor(this as *mut TestFactoryBase);
    }
}

impl testing_RegisterTest_Lambda_FactoryImpl_2318_570a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_f8900.0.0.slots as *const rt::Table;
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::dtor(&raw mut (*this).factory_);
        TestFactoryBase::dtor(this as *mut TestFactoryBase);
    }
}

impl testing_RegisterTest_Lambda_FactoryImpl_2318_46586 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, f: *mut InsertSyntheticTestCase_Lambda) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_8d100.0.0.slots as *const rt::Table;
        InsertSyntheticTestCase_Lambda::ctor(&raw mut (*this).factory_, f);
    }
}

impl testing_RegisterTest_Lambda_FactoryImpl_2318_570a8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, f: *mut TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda) {
        *(this as *mut TestFactoryBase) = TestFactoryBase::new();
        (*this).base.vptr =
            &raw const testing_RegisterTest_Lambda_FactoryImpl_VTABLE_2318_f8900.0.0.slots as *const rt::Table;
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::ctor(&raw mut (*this).factory_, f);
    }
}

impl testing_RegisterTest_Lambda_FactoryImpl_2318_46586 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        InsertSyntheticTestCase_Lambda::call(&raw const (*this).factory_) as *mut Test
    }
}

impl testing_RegisterTest_Lambda_FactoryImpl_2318_570a8 {
    #[inline]
    pub unsafe fn CreateTest(this: *mut Self) -> *mut Test {
        TypeParameterizedTestSuiteRegistry_CheckForInstantiations_Lambda::call(&raw const (*this).factory_) as *mut Test
    }
}

#[inline]
pub unsafe fn RUN_ALL_TESTS() -> i32 { UnitTest::Run(UnitTest::GetInstance()) }
