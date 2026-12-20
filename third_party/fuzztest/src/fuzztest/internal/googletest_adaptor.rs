// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.cc, third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h

use crate::imports::{
    StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref, abort, ctor_i8_ptr_i32_WarningTag, exit, getenv, op_shl_string_view,
    stderr,
};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_DeathTest;
use crate::lib::__optional::optional::{__optional_storage_base_string, optional_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_const_TestInfo_ptr, vector_string};
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::FunctionRef;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::LogMessage;
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::strings::str_cat::AlphaNum;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::FPrintF;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_aca53,
    testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_f4fc3,
};
use crate::third_party::abseil_cpp::absl::status::internal::statusor_internal::OperatorBase;
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::fuzztest::src::fuzztest::internal::configuration::Configuration;
use crate::third_party::fuzztest::src::fuzztest::internal::corpus_database::CorpusDatabase;
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    ForEachTest, GetSetUpTestSuite, GetTearDownTestSuite,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTest, FuzzTestFuzzerImpl, RegressionTestNameForCrashingInput, Runtime, run_mode,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EmptyTestEventListener, Test, TestEventListeners, TestInfo, TestSuite,
    Test_Setup_should_be_spelled_SetUp, UnitTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::ExitedWithCode;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteRegistry;
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, GetBoolAssertionFailureMessage};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, InDeathTestChild,
};

impl GTest_TestAdaptor {
    pub unsafe fn GetFuzzTestsInCurrentShard(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _result = rt::guard(ret);
        {
            rt::local!(range_1, vector_const_TestInfo_ptr);
            GetRegisteredTests(range_1);
            let _range_1 = rt::guard(range_1);
            for test in
                rt::values(vector_const_TestInfo_ptr::begin(range_1).__i_, vector_const_TestInfo_ptr::end(range_1).__i_)
            {
                if !TestInfo::should_run(test) {
                    continue;
                }
                if TestInfo::is_in_another_shard(test) {
                    continue;
                }
                for fuzztest in rt::each(
                    vector_string::begin_const(&raw const (*this).configuration_.fuzz_tests).__i_,
                    vector_string::end_const(&raw const (*this).configuration_.fuzz_tests).__i_,
                ) {
                    if {
                        let mut t_2 = rt::room!(AlphaNum);
                        let mut t_3 = rt::room!(AlphaNum);
                        let mut t_4 = rt::room!(AlphaNum);
                        rt::temp!(t_1, basic_string<i8>);
                        StrCat_AlphaNum_ref_AlphaNum_ref_AlphaNum_ref(
                            t_1.p(),
                            {
                                t_2 = AlphaNum::new(TestInfo::test_suite_name(test));
                                &raw const t_2
                            },
                            {
                                t_3 = AlphaNum::new(c".".as_ptr());
                                &raw const t_3
                            },
                            {
                                t_4 = AlphaNum::new(TestInfo::name(test));
                                &raw const t_4
                            },
                        );
                        op_eq_i8_char_traits_i8_allocator_i8_string_ref(fuzztest, t_1.live())
                    } {
                        vector_string::__Cr_push_back_string_ref_ccded(ret, fuzztest);
                        break;
                    }
                }
            }
        }
        core::mem::forget(_result);
    }
}

pub unsafe fn RegisterFuzzTestAsGTest_GTest_TestAdaptor(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
    crashing_input_path: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(fixture_factory, RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>);
    (*fixture_factory).argc = argc;
    (*fixture_factory).argv = argv;
    (*fixture_factory).test = test;
    Configuration::internal_ctor_Configuration_ref_01bc5(&raw mut (*fixture_factory).configuration, configuration);
    let _fixture_factory = rt::guard(fixture_factory);
    if crashing_input_path.empty() {
        {
            rt::temp!(t_1, RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>);
            testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_aca53(
                <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::suite_name(test)),
                <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::test_name(test)),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::file(test)),
                FuzzTest::line(test),
                {
                    RegisterFuzzTestAsGTest_Lambda::<GTest_TestAdaptor>::ctor(t_1.p(), fixture_factory);
                    t_1.live()
                },
            );
        }
        return;
    }
    rt::local!(regression_test_name, StatusOr<basic_string<i8>>);
    RegressionTestNameForCrashingInput(
        regression_test_name,
        <basic_string<i8>>::to_string_view(FuzzTest::test_name(test)),
        crashing_input_path,
    );
    let _regression_test_name = rt::guard(regression_test_name);
    if !<StatusOr<basic_string<i8>>>::absl_ok_const_2a577(regression_test_name) {
        {
            rt::temp!(t_2, LogMessage);
            ctor_i8_ptr_i32_WarningTag(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.cc".as_ptr(),
                63,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                LogMessage::op_shl_i8_array_ref::<9>(
                    LogMessage::op_shl_i8_array_ref::<45>(
                        op_shl_string_view(
                            LogMessage::op_shl_i8_array_ref::<55>(
                                LogMessage::InternalStream(t_2.live()),
                                c"Failed to get regression test name for crashing input ".as_ptr() as *const [i8; 55],
                            ),
                            crashing_input_path,
                        ),
                        c". Not registering a regression test for it. ".as_ptr() as *const [i8; 45],
                    ),
                    c"Status: ".as_ptr() as *const [i8; 9],
                ),
                <StatusOr<basic_string<i8>>>::status_const(regression_test_name),
            ));
        }
        return;
    }
    {
        rt::temp!(t_3, RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor>);
        testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_aca53(
            <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::suite_name(test)),
            <basic_string<i8>>::__Cr_c_str_const_e0295(OperatorBase::<basic_string<i8>>::op_arrow_const(
                regression_test_name as *const OperatorBase<basic_string<i8>>,
            )),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::file(test)),
            FuzzTest::line(test),
            {
                RegisterFuzzTestAsGTest_Lambda::<GTest_TestAdaptor>::ctor(t_3.p(), fixture_factory);
                t_3.live()
            },
        );
    }
}

pub unsafe fn RegisterFuzzTestAsGTest_Test(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
    crashing_input_path: basic_string_view<i8, char_traits_i8>,
) {
    rt::local!(fixture_factory, RegisterFuzzTestAsGTest_Lambda<Test>);
    (*fixture_factory).argc = argc;
    (*fixture_factory).argv = argv;
    (*fixture_factory).test = test;
    Configuration::internal_ctor_Configuration_ref_01bc5(&raw mut (*fixture_factory).configuration, configuration);
    let _fixture_factory = rt::guard(fixture_factory);
    if crashing_input_path.empty() {
        {
            rt::temp!(t_1, RegisterFuzzTestAsGTest_Lambda<Test>);
            testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_f4fc3(
                <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::suite_name(test)),
                <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::test_name(test)),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::file(test)),
                FuzzTest::line(test),
                {
                    RegisterFuzzTestAsGTest_Lambda::<Test>::ctor(t_1.p(), fixture_factory);
                    t_1.live()
                },
            );
        }
        return;
    }
    rt::local!(regression_test_name, StatusOr<basic_string<i8>>);
    RegressionTestNameForCrashingInput(
        regression_test_name,
        <basic_string<i8>>::to_string_view(FuzzTest::test_name(test)),
        crashing_input_path,
    );
    let _regression_test_name = rt::guard(regression_test_name);
    if !<StatusOr<basic_string<i8>>>::absl_ok_const_2a577(regression_test_name) {
        {
            rt::temp!(t_2, LogMessage);
            ctor_i8_ptr_i32_WarningTag(
                t_2.p(),
                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.cc".as_ptr(),
                63,
            );
            rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::op_shl_Status(
                LogMessage::op_shl_i8_array_ref::<9>(
                    LogMessage::op_shl_i8_array_ref::<45>(
                        op_shl_string_view(
                            LogMessage::op_shl_i8_array_ref::<55>(
                                LogMessage::InternalStream(t_2.live()),
                                c"Failed to get regression test name for crashing input ".as_ptr() as *const [i8; 55],
                            ),
                            crashing_input_path,
                        ),
                        c". Not registering a regression test for it. ".as_ptr() as *const [i8; 45],
                    ),
                    c"Status: ".as_ptr() as *const [i8; 9],
                ),
                <StatusOr<basic_string<i8>>>::status_const(regression_test_name),
            ));
        }
        return;
    }
    {
        rt::temp!(t_3, RegisterFuzzTestAsGTest_Lambda<Test>);
        testing_RegisterTest_Lambda_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i8_ptr_i32_Lambda_2_f4fc3(
            <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::suite_name(test)),
            <basic_string<i8>>::__Cr_c_str_const_e0295(OperatorBase::<basic_string<i8>>::op_arrow_const(
                regression_test_name as *const OperatorBase<basic_string<i8>>,
            )),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            <basic_string<i8>>::__Cr_c_str_const_e0295(FuzzTest::file(test)),
            FuzzTest::line(test),
            {
                RegisterFuzzTestAsGTest_Lambda::<Test>::ctor(t_3.p(), fixture_factory);
                t_3.live()
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFuzzTestAsGTest_Lambda<T> {
    pub argc: *mut i32,
    pub argv: *mut *mut *mut i8,
    pub test: *mut FuzzTest,
    pub configuration: Configuration,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> rt::Destroy for RegisterFuzzTestAsGTest_Lambda<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegisterFuzzTestAsGTest_Lambda<T>) { RegisterFuzzTestAsGTest_Lambda::<T>::dtor(this) }
}

impl<T: Copy> RegisterFuzzTestAsGTest_Lambda<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).argc = (*p1).argc;
        (*this).argv = (*p1).argv;
        (*this).test = (*p1).test;
        Configuration::internal_ctor_Configuration_ref_77277(
            &raw mut (*this).configuration,
            &raw mut (*p1).configuration,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Configuration::dtor(&raw mut (*this).configuration); }
}

impl RegisterFuzzTestAsGTest_Lambda<Test> {
    #[inline]
    pub unsafe fn local_call_c6fff(this: *mut Self) -> *mut Test {
        rt::temp!(t_2, Configuration);
        let p_1 = rt::operator_new(size_of::<GTest_TestAdaptor>()) as *mut GTest_TestAdaptor;
        GTest_TestAdaptor::ctor(p_1, (*this).test, (*this).argc, (*this).argv, {
            Configuration::internal_ctor_Configuration_ref_77277(t_2.p(), &raw mut (*this).configuration);
            t_2.live()
        });
        p_1 as *mut Test
    }
}

impl RegisterFuzzTestAsGTest_Lambda<GTest_TestAdaptor> {
    #[inline]
    pub unsafe fn local_call_35eea(this: *mut Self) -> *mut GTest_TestAdaptor {
        rt::temp!(t_2, Configuration);
        let p_1 = rt::operator_new(size_of::<GTest_TestAdaptor>()) as *mut GTest_TestAdaptor;
        GTest_TestAdaptor::ctor(p_1, (*this).test, (*this).argc, (*this).argv, {
            Configuration::internal_ctor_Configuration_ref_77277(t_2.p(), &raw mut (*this).configuration);
            t_2.live()
        });
        p_1
    }
}

pub unsafe fn RegisterSeparateRegressionTestForEachCrashingInput_GTest_TestAdaptor(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
) {
    if !(*configuration).reproduce_findings_as_separate_tests {
        return;
    }
    rt::local!(corpus_database, CorpusDatabase);
    CorpusDatabase::ctor(corpus_database, configuration);
    let _corpus_database = rt::guard(corpus_database);
    rt::local!(crash_inputs, vector_string);
    {
        rt::temp!(t_1, basic_string<i8>);
        FuzzTest::full_name(t_1.p(), test);
        CorpusDatabase::GetCrashingInputsIfAny(
            crash_inputs,
            corpus_database,
            <basic_string<i8>>::to_string_view(t_1.live()),
        );
    }
    let _crash_inputs = rt::guard(crash_inputs);
    for input in rt::each(vector_string::begin_const(crash_inputs).__i_, vector_string::end_const(crash_inputs).__i_) {
        rt::local!(updated_configuration, Configuration);
        Configuration::internal_ctor_Configuration_ref_01bc5(updated_configuration, configuration);
        let _updated_configuration = rt::guard(updated_configuration);
        optional_string::__Cr_op_assign_string_ref_0_string_ref_444_8a336(
            &raw mut (*updated_configuration).crashing_input_to_reproduce,
            input,
        );
        RegisterFuzzTestAsGTest_GTest_TestAdaptor(
            argc,
            argv,
            test,
            updated_configuration,
            <basic_string<i8>>::to_string_view(input),
        );
    }
}

pub unsafe fn RegisterSeparateRegressionTestForEachCrashingInput_Test(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
) {
    if !(*configuration).reproduce_findings_as_separate_tests {
        return;
    }
    rt::local!(corpus_database, CorpusDatabase);
    CorpusDatabase::ctor(corpus_database, configuration);
    let _corpus_database = rt::guard(corpus_database);
    rt::local!(crash_inputs, vector_string);
    {
        rt::temp!(t_1, basic_string<i8>);
        FuzzTest::full_name(t_1.p(), test);
        CorpusDatabase::GetCrashingInputsIfAny(
            crash_inputs,
            corpus_database,
            <basic_string<i8>>::to_string_view(t_1.live()),
        );
    }
    let _crash_inputs = rt::guard(crash_inputs);
    for input in rt::each(vector_string::begin_const(crash_inputs).__i_, vector_string::end_const(crash_inputs).__i_) {
        rt::local!(updated_configuration, Configuration);
        Configuration::internal_ctor_Configuration_ref_01bc5(updated_configuration, configuration);
        let _updated_configuration = rt::guard(updated_configuration);
        optional_string::__Cr_op_assign_string_ref_0_string_ref_444_8a336(
            &raw mut (*updated_configuration).crashing_input_to_reproduce,
            input,
        );
        RegisterFuzzTestAsGTest_Test(
            argc,
            argv,
            test,
            updated_configuration,
            <basic_string<i8>>::to_string_view(input),
        );
    }
}

pub unsafe fn RegisterTests_GTest_TestAdaptor(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
) {
    RegisterFuzzTestAsGTest_GTest_TestAdaptor(
        argc,
        argv,
        test,
        configuration,
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    );
    RegisterSeparateRegressionTestForEachCrashingInput_GTest_TestAdaptor(argc, argv, test, configuration);
}

pub unsafe fn RegisterTests_Test(
    argc: *mut i32,
    argv: *mut *mut *mut i8,
    test: *mut FuzzTest,
    configuration: *const Configuration,
) {
    RegisterFuzzTestAsGTest_Test(
        argc,
        argv,
        test,
        configuration,
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
    );
    RegisterSeparateRegressionTestForEachCrashingInput_Test(argc, argv, test, configuration);
}

/// Registers FUZZ_TEST as GoogleTest TEST-s.
pub unsafe fn RegisterFuzzTestsAsGoogleTests(
    mut argc: *mut i32,
    mut argv: *mut *mut *mut i8,
    configuration: *const Configuration,
) {
    ForEachTest(FunctionRef::<unsafe fn(usize, *mut FuzzTest)>::absl_new_Lambda_void_Lambda_ref_111_ff247(
        &mut RegisterFuzzTestsAsGoogleTests_Lambda { argc: &raw mut argc, argv: &raw mut argv, configuration },
    ));
    TestEventListeners::Append(
        UnitTest::listeners(UnitTest::GetInstance()),
        &raw mut (*rt::new_at(
            rt::operator_new(size_of::<GTest_EventListener_cf9d>()) as *mut GTest_EventListener_cf9d,
            GTest_EventListener_cf9d::new(),
        ))
        .base
        .base,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterFuzzTestsAsGoogleTests_Lambda {
    pub argc: *mut *mut i32,
    pub argv: *mut *mut *mut *mut i8,
    pub configuration: *const Configuration,
}

impl RegisterFuzzTestsAsGoogleTests_Lambda {
    #[inline]
    pub unsafe fn call_FuzzTest(this: *const Self, test: *mut FuzzTest) {
        if FuzzTest::uses_fixture(test) {
            RegisterTests_GTest_TestAdaptor(*(*this).argc, *(*this).argv, test, (*this).configuration);
        } else {
            RegisterTests_Test(*(*this).argc, *(*this).argv, test, (*this).configuration);
        }
    }
}

/// A singleton validator class with Run() called when GoogleTest begins to run
/// the tests.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestListingModeValidator {
    pub listing_mode_: bool,
}

impl FuzzTestListingModeValidator {
    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        if (*this).listing_mode_ {
            // Since InitFuzzTest calls std::exit after listing the fuzz tests, we
            // would not reach here if InitFuzzTest is called before.
            FPrintF(*stderr.p(), &FormatSpecTemplate::new(c"[!] --list_fuzz_tests not handled by InitFuzzTest - fuzz tests would not be listed even if defined.\n".as_ptr()));
            exit(0);
        }
    }

    #[inline]
    pub unsafe fn set_listing_mode(this: *mut Self, listing_mode: bool) { (*this).listing_mode_ = listing_mode; }

    #[inline]
    pub unsafe fn GetInstance() -> *mut Self {
        if FuzzTestListingModeValidator_GetInstance_instance_guard.begin() {
            *FuzzTestListingModeValidator_GetInstance_instance.p() =
                FuzzTestListingModeValidator_GetInstance_Lambda::call(
                    &FuzzTestListingModeValidator_GetInstance_Lambda { _empty: 0 },
                );
            FuzzTestListingModeValidator_GetInstance_instance_guard.end();
        }
        *FuzzTestListingModeValidator_GetInstance_instance.p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzTestListingModeValidator_GetInstance_Lambda {
    pub _empty: u8,
}

impl FuzzTestListingModeValidator_GetInstance_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut FuzzTestListingModeValidator {
        FuzzTestListingModeValidator::RegisterGoogleTestListener(
            FuzzTestListingModeValidator_GetInstance_Lambda_call_instance.p(),
        );
        FuzzTestListingModeValidator_GetInstance_Lambda_call_instance.p()
    }
}

pub static FuzzTestListingModeValidator_GetInstance_instance: rt::Global<*mut FuzzTestListingModeValidator> =
    rt::Global::zeroed();

pub static FuzzTestListingModeValidator_GetInstance_instance_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static FuzzTestListingModeValidator_GetInstance_Lambda_call_instance: rt::Global<FuzzTestListingModeValidator> =
    rt::Global::zeroed();

/// The proxy GoogleTest listener that calls the validator, needed as a separate
/// class since GoogleTest takes the life-time of the listener.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidatorProxyListener {
    pub base: EmptyTestEventListener,
    pub validator_: *mut FuzzTestListingModeValidator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValidatorProxyListener_vtable {
    pub destroy: unsafe fn(*mut ValidatorProxyListener),
    pub delete: unsafe fn(*mut ValidatorProxyListener),
    pub OnTestProgramStart: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut ValidatorProxyListener, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut ValidatorProxyListener, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut ValidatorProxyListener, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut ValidatorProxyListener, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut ValidatorProxyListener, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut ValidatorProxyListener, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut ValidatorProxyListener, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut ValidatorProxyListener, *const UnitTest),
}

pub static ValidatorProxyListener_VTABLE: rt::Const<(rt::VTable<ValidatorProxyListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValidatorProxyListener_vtable {
            destroy: ValidatorProxyListener::dtor,
            delete: |p0| unsafe {
                ValidatorProxyListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: ValidatorProxyListener::OnTestProgramStart,
            OnTestIterationStart: |p0, p1, p2| unsafe {
                EmptyTestEventListener::OnTestIterationStart(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            OnEnvironmentsSetUpStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsSetUpEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestSuiteStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestStart: |p0, p1| unsafe { EmptyTestEventListener::OnTestStart(p0 as *mut EmptyTestEventListener, p1) },
            OnTestDisabled: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestDisabled(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestPartResult: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestPartResult(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestEnd: |p0, p1| unsafe { EmptyTestEventListener::OnTestEnd(p0 as *mut EmptyTestEventListener, p1) },
            OnTestSuiteEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationEnd: |p0, p1, p2| unsafe {
                EmptyTestEventListener::OnTestIterationEnd(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            OnTestProgramEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramEnd(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl ValidatorProxyListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmptyTestEventListener::dtor(this as *mut EmptyTestEventListener); }

    #[inline]
    pub unsafe fn OnTestProgramStart(this: *mut Self, unit_test: *const UnitTest) {
        FuzzTestListingModeValidator::Run((*this).validator_);
    }

    #[inline]
    pub unsafe fn new(validator: *mut FuzzTestListingModeValidator) -> Self {
        let mut this = Self { base: EmptyTestEventListener::new(), validator_: validator };
        this.base.base.vptr = &raw const ValidatorProxyListener_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl FuzzTestListingModeValidator {
    pub unsafe fn RegisterGoogleTestListener(this: *mut Self) {
        TestEventListeners::Append(
            UnitTest::listeners(UnitTest::GetInstance()),
            &raw mut (*rt::new_at(
                rt::operator_new(size_of::<ValidatorProxyListener>()) as *mut ValidatorProxyListener,
                ValidatorProxyListener::new(this),
            ))
            .base
            .base,
        );
    }
}

/// Set listing mode validator for GoogleTest to check that fuzz test listing was
/// properly handled.
pub unsafe fn SetFuzzTestListingModeValidatorForGoogleTest(listing_mode: bool) {
    FuzzTestListingModeValidator::set_listing_mode(FuzzTestListingModeValidator::GetInstance(), listing_mode);
}

/// Returns the list of registered tests.
pub unsafe fn GetRegisteredTests(ret: *mut vector_const_TestInfo_ptr) {
    *ret = vector_const_TestInfo_ptr::new();
    let _result = rt::guard(ret);
    let unit_test = UnitTest::GetInstance();
    // TODO(b/416466508): Remove this call once the bug is fixed. This function is
    // internal to GoogleTest.
    ParameterizedTestSuiteRegistry::RegisterTests(UnitTest::parameterized_test_registry(unit_test));
    let mut i: i32 = 0;
    while i < UnitTest::total_test_suite_count(unit_test) {
        let mut j: i32 = 0;
        while j < TestSuite::total_test_count(UnitTest::GetTestSuite(unit_test, i)) {
            vector_const_TestInfo_ptr::__Cr_push_back_T_780bf(
                ret,
                TestSuite::GetTestInfo(UnitTest::GetTestSuite(unit_test, i), j),
            );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_result);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTest_TestAdaptor {
    pub base: Test,
    pub test_: *mut FuzzTest,
    pub argc_: *mut i32,
    pub argv_: *mut *mut *mut i8,
    pub configuration_: Configuration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTest_TestAdaptor_vtable {
    pub destroy: unsafe fn(*mut GTest_TestAdaptor),
    pub delete: unsafe fn(*mut GTest_TestAdaptor),
    pub SetUp: unsafe fn(*mut GTest_TestAdaptor),
    pub TearDown: unsafe fn(*mut GTest_TestAdaptor),
    pub TestBody: unsafe fn(*mut GTest_TestAdaptor),
    pub Setup: unsafe fn(*mut GTest_TestAdaptor) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GTest_TestAdaptor_VTABLE: rt::Const<(rt::VTable<GTest_TestAdaptor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GTest_TestAdaptor_vtable {
            destroy: GTest_TestAdaptor::dtor,
            delete: |p0| unsafe {
                GTest_TestAdaptor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: GTest_TestAdaptor::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl GTest_TestAdaptor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const GTest_TestAdaptor_VTABLE.0.0.slots as *const rt::Table;
        Configuration::dtor(&raw mut (*this).configuration_);
        Test::dtor(this as *mut Test);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        test: *mut FuzzTest,
        argc: *mut i32,
        argv: *mut *mut *mut i8,
        configuration: *mut Configuration,
    ) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GTest_TestAdaptor_VTABLE.0.0.slots as *const rt::Table;
        (*this).test_ = test;
        (*this).argc_ = argc;
        (*this).argv_ = argv;
        Configuration::internal_ctor_Configuration_ref_77277(&raw mut (*this).configuration_, configuration);
    }

    #[inline]
    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        Test::RecordProperty(
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"fuzz_test".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"true".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        );
        let mut test = FuzzTest::make((*this).test_);
        let _test = rt::guard(&raw mut test);
        {
            rt::temp!(t_1, vector_string);
            Self::GetFuzzTestsInCurrentShard(t_1.p(), this);
            vector_string::__Cr_op_assign_vector_string_ref_03688(
                &raw mut (*this).configuration_.fuzz_tests_in_current_shard,
                t_1.live(),
            );
        }
        // We replay a reproducer in the same process to help debugging when
        // (1) we're replaying a single reproducer and (2) we're running locally.
        let running_locally = getenv(c"FUZZTEST_RUNNING_UNDER_CI".as_ptr()).is_null();
        (*this).configuration_.replay_in_single_process = __optional_storage_base_string::__Cr_has_value_const_c7ad7(
            &raw const (*this).configuration_.crashing_input_to_reproduce.base.base.base.base.base,
        ) && UnitTest::test_to_run_count(UnitTest::GetInstance())
            == 1
            && running_locally;
        if Runtime::run_mode(Runtime::instance()) == run_mode::kUnitTest {
            // In "bug reproduction" mode, sometimes we need to reproduce multiple
            // bugs, i.e., run multiple tests that lead to a crash.

            // EXPECT_EXIT is required in the death-test subprocess, but in
            // the subprocess there's only one test to run.
            let needs_subprocess = __optional_storage_base_string::__Cr_has_value_const_c7ad7(
                &raw const (*this).configuration_.crashing_input_to_reproduce.base.base.base.base.base,
            ) && (!(*this).configuration_.replay_in_single_process || InDeathTestChild());
            if needs_subprocess {
                __Cr_function_fn_d0930::op_assign_Lambda_void(
                    &raw mut (*this).configuration_.preprocess_crash_reproducing,
                    &mut GTest_TestAdaptor_TestBody_Lambda { _empty: 0 },
                );
                // `RunInUnitTestMode` is supposed to fail and we wish to show the
                // failure to the user. Directly running the test would terminate the
                // process and using `EXPECT_DEATH` causes the test to pass. We use
                // `EXPECT_EXIT` so that the test exit unsuccessfully, meaning that the
                // test below fails without terminating the process.

                loop {
                    if jump == 0 && AlwaysTrue() {
                        let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                        if {
                            rt::temp!(t_2, Matcher_string_ref);
                            !DeathTest::Create(c"(test->RunInUnitTestMode(configuration_), void( R\"( FuzzTest failure! Please see 'actual message' below for the crash report. )\"), std::exit(0))".as_ptr(), {
                                MakeDeathTestMatcher(t_2.p(), rt::EMPTY.as_ptr());
                                t_2.live()
                            }, c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h".as_ptr(), 83, &raw mut gtest_dt)
                        } {
                            jump = 1;
                            continue;
                        }
                        if !gtest_dt.is_null() {
                            let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                            match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                                DeathTest::OVERSEE_TEST => {
                                    if {
                                        let mut t_3 = rt::room!(ExitedWithCode);
                                        !DeathTestImpl::Passed(
                                            gtest_dt as *mut DeathTestImpl,
                                            ExitedWithCode::call(
                                                {
                                                    ExitedWithCode::ctor(&raw mut t_3, 0);
                                                    &raw mut t_3
                                                },
                                                ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest),
                                            ),
                                        )
                                    } {
                                        jump = 1;
                                        continue;
                                    }
                                }
                                DeathTest::EXECUTE_TEST => {
                                    let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                                    if AlwaysTrue() {
                                        let this_4 = test.op_arrow();
                                        FuzzTestFuzzerImpl::RunInUnitTestMode(
                                            this_4 as *mut FuzzTestFuzzerImpl,
                                            &raw const (*this).configuration_,
                                        );
                                        exit(0);
                                    }
                                    DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                                }
                                _ => {}
                            }
                        }
                    } else {
                        jump = 0;
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h".as_ptr(),
                                83,
                                DeathTest::LastMessage(),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                    break;
                }
            } else {
                {
                    let this_8 = test.op_arrow();
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(
                            FuzzTestFuzzerImpl::RunInUnitTestMode(
                                this_8 as *mut FuzzTestFuzzerImpl,
                                &raw const (*this).configuration_,
                            ) || Runtime::skipping_requested(Runtime::instance()),
                        ),
                        expected_result: true,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_12, basic_string<i8>);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = Message::op_shl_i8_array_ref::<83>(
                                t_9.live(),
                                c"Failure(s) found in the unit-test mode - please see the test log for more details."
                                    .as_ptr() as *const [i8; 83],
                            ) as *const Message;
                            AssertHelper::ctor_string_view(
                                t_11.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h"
                                        .as_ptr(),
                                    __size_: 69,
                                    _of: std::marker::PhantomData,
                                },
                                89,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"test->RunInUnitTestMode(configuration_) || Runtime::instance().skipping_requested()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_12.live()
                                }),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                    }
                }
            }
        } else {
            // TODO(b/245753736): Consider using `tolerate_failure` when FuzzTest can
            // tolerate crashes in fuzzing mode.
            {
                let this_13 = test.op_arrow();
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        FuzzTestFuzzerImpl::RunInFuzzingMode(
                            this_13 as *mut FuzzTestFuzzerImpl,
                            (*this).argc_,
                            (*this).argv_,
                            &raw const (*this).configuration_,
                        ) || Runtime::skipping_requested(Runtime::instance()),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_14, Message);
                        rt::temp!(t_17, basic_string<i8>);
                        rt::temp!(t_16, AssertHelper);
                        Message::ctor(t_14.p());
                        let a_15 = Message::op_shl_i8_array_ref::<81>(
                            t_14.live(),
                            c"Failure(s) found in the fuzzing mode - please see the test log for more details.".as_ptr()
                                as *const [i8; 81],
                        ) as *const Message;
                        AssertHelper::ctor_string_view(
                            t_16.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../third_party/fuzztest/src/fuzztest/internal/googletest_adaptor.h"
                                    .as_ptr(),
                                __size_: 69,
                                _of: std::marker::PhantomData,
                            },
                            97,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_17.p(), &raw const gtest_are_.assertion_result, c"test->RunInFuzzingMode(argc_, argv_, configuration_) || Runtime::instance().skipping_requested()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                t_17.live()
                            }),
                        );
                        AssertHelper::op_assign(t_16.live(), a_15);
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTest_TestAdaptor_TestBody_Lambda {
    pub _empty: u8,
}

impl GTest_TestAdaptor_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        // EXPECT_EXIT disables event forwarding in gtest and as a result,
        // EXPECT/ASSERT-s are disabled. Here, we overwrite this option.
        TestEventListeners::SuppressEventForwarding(UnitTest::listeners(UnitTest::GetInstance()), false);
    }
}

impl GTest_TestAdaptor {
    #[inline]
    pub unsafe fn SetUpTestSuite() {
        let set_up_test_suite = GetSetUpTestSuite(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
            TestSuite::name(UnitTest::current_test_suite(UnitTest::GetInstance())),
        ));
        if !set_up_test_suite.is_none() {
            rt::known(set_up_test_suite)();
        }
    }

    #[inline]
    pub unsafe fn TearDownTestSuite() {
        let tear_down_test_suite =
            GetTearDownTestSuite(basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(TestSuite::name(
                UnitTest::current_test_suite(UnitTest::GetInstance()),
            )));
        if !tear_down_test_suite.is_none() {
            rt::known(tear_down_test_suite)();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTest_EventListener_cf9d {
    pub base: EmptyTestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GTest_EventListener_cf9d_vtable {
    pub destroy: unsafe fn(*mut GTest_EventListener_cf9d),
    pub delete: unsafe fn(*mut GTest_EventListener_cf9d),
    pub OnTestProgramStart: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest),
    pub OnTestIterationStart: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest, i32),
    pub OnEnvironmentsSetUpStart: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest),
    pub OnEnvironmentsSetUpEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest),
    pub OnTestSuiteStart: unsafe fn(*mut GTest_EventListener_cf9d, *const TestSuite),
    pub OnTestCaseStart: unsafe fn(*mut GTest_EventListener_cf9d, *const TestSuite),
    pub OnTestStart: unsafe fn(*mut GTest_EventListener_cf9d, *const TestInfo),
    pub OnTestDisabled: unsafe fn(*mut GTest_EventListener_cf9d, *const TestInfo),
    pub OnTestPartResult: unsafe fn(*mut GTest_EventListener_cf9d, *const TestPartResult),
    pub OnTestEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const TestInfo),
    pub OnTestSuiteEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const TestSuite),
    pub OnTestCaseEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const TestSuite),
    pub OnEnvironmentsTearDownStart: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest),
    pub OnEnvironmentsTearDownEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest),
    pub OnTestIterationEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest, i32),
    pub OnTestProgramEnd: unsafe fn(*mut GTest_EventListener_cf9d, *const UnitTest),
}

pub static GTest_EventListener_cf9d_VTABLE: rt::Const<(rt::VTable<GTest_EventListener_cf9d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GTest_EventListener_cf9d_vtable {
            destroy: GTest_EventListener_cf9d::dtor,
            delete: |p0| unsafe {
                GTest_EventListener_cf9d::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTestProgramStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationStart: |p0, p1, p2| unsafe {
                EmptyTestEventListener::OnTestIterationStart(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            OnEnvironmentsSetUpStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsSetUpEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsSetUpEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestSuiteStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestStart: |p0, p1| unsafe { EmptyTestEventListener::OnTestStart(p0 as *mut EmptyTestEventListener, p1) },
            OnTestDisabled: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestDisabled(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestPartResult: GTest_EventListener_cf9d::OnTestPartResult,
            OnTestEnd: |p0, p1| unsafe { EmptyTestEventListener::OnTestEnd(p0 as *mut EmptyTestEventListener, p1) },
            OnTestSuiteEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestSuiteEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestCaseEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestCaseEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownStart: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownStart(p0 as *mut EmptyTestEventListener, p1)
            },
            OnEnvironmentsTearDownEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnEnvironmentsTearDownEnd(p0 as *mut EmptyTestEventListener, p1)
            },
            OnTestIterationEnd: |p0, p1, p2| unsafe {
                EmptyTestEventListener::OnTestIterationEnd(p0 as *mut EmptyTestEventListener, p1, p2)
            },
            OnTestProgramEnd: |p0, p1| unsafe {
                EmptyTestEventListener::OnTestProgramEnd(p0 as *mut EmptyTestEventListener, p1)
            },
        },
    },));

impl GTest_EventListener_cf9d {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: EmptyTestEventListener::new() };
        this.base.base.vptr = &raw const GTest_EventListener_cf9d_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EmptyTestEventListener::dtor(this as *mut EmptyTestEventListener); }

    #[inline]
    pub unsafe fn OnTestPartResult(this: *mut Self, test_part_result: *const TestPartResult) {
        if !TestPartResult::failed(test_part_result) {
            return;
        }
        let runtime = Runtime::instance();
        if !Runtime::reporter_enabled(runtime) {
            return;
        }
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"GoogleTest assertion failure".as_ptr(), rt::zeroed!(allocator<i8>));
            Runtime::SetCrashTypeIfUnset(runtime, t_1.live());
        }
        if Runtime::run_mode(runtime) == run_mode::kFuzz {
            if Runtime::should_terminate_on_non_fatal_failure(runtime) {
                // The SIGABRT will trigger a report.
                abort();
            }
        } else {
            // Otherwise, we report it manually.
            Runtime::PrintReportOnDefaultSink(runtime);
        }
        Runtime::SetExternalFailureDetected(runtime, true);
    }
}
