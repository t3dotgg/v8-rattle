// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-json-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_94cd_894cd, __Cr_unique_ptr_b675_cb675, make_unique_T_712, unique_ptr_2992, unique_ptr_3889,
    unique_ptr_781c, unique_ptr_e1ee,
};
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __optional_move_base_TorqueMessage_0, __optional_storage_base_TorqueMessage,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::JsonArray;
use crate::lib::map::JsonObject;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{JsonParserResult, ParseJson};
use crate::src::torque::utils::TorqueMessage;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    HasSubstrMatcher_string, MakePredicateFormatterFromMatcher_6e65,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    HasSubstr, PredicateFormatterFromMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonPrimitives_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonPrimitives_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerJson_TestJsonPrimitives_Test),
    pub delete: unsafe fn(*mut LanguageServerJson_TestJsonPrimitives_Test),
    pub SetUp: unsafe fn(*mut LanguageServerJson_TestJsonPrimitives_Test),
    pub TearDown: unsafe fn(*mut LanguageServerJson_TestJsonPrimitives_Test),
    pub TestBody: unsafe fn(*mut LanguageServerJson_TestJsonPrimitives_Test),
    pub Setup: unsafe fn(*mut LanguageServerJson_TestJsonPrimitives_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerJson_TestJsonPrimitives_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJson_TestJsonPrimitives_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJson_TestJsonPrimitives_Test_vtable {
        destroy: LanguageServerJson_TestJsonPrimitives_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerJson_TestJsonPrimitives_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerJson_TestJsonPrimitives_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerJson_TestJsonPrimitives_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerJson_TestJsonPrimitives_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(true_result, JsonValue);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, JsonParserResult);
            ParseJson(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"true".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            JsonValue::ctor_JsonValue_ref(true_result, &raw mut (*t_1.live()).value);
        }
        let _true_result = rt::guard(true_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"true_result.tag".as_ptr(),
                c"JsonValue::BOOL".as_ptr(),
                &raw const (*true_result).tag,
                &JsonValue::BOOL,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"true_result.ToBool()".as_ptr(),
                c"true".as_ptr(),
                &JsonValue::ToBool(true_result),
                &true,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        rt::local!(false_result, JsonValue);
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, JsonParserResult);
            ParseJson(t_9.p(), {
                <basic_string<i8>>::ctor_0(t_10.p(), c"false".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            });
            JsonValue::ctor_JsonValue_ref(false_result, &raw mut (*t_9.live()).value);
        }
        let _false_result = rt::guard(false_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"false_result.tag".as_ptr(),
                c"JsonValue::BOOL".as_ptr(),
                &raw const (*false_result).tag,
                &JsonValue::BOOL,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"false_result.ToBool()".as_ptr(),
                c"false".as_ptr(),
                &JsonValue::ToBool(false_result),
                &false,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        rt::local!(null_result, JsonValue);
        {
            rt::temp!(t_18, basic_string<i8>);
            rt::temp!(t_17, JsonParserResult);
            ParseJson(t_17.p(), {
                <basic_string<i8>>::ctor_0(t_18.p(), c"null".as_ptr(), rt::zeroed!(allocator<i8>));
                t_18.live()
            });
            JsonValue::ctor_JsonValue_ref(null_result, &raw mut (*t_17.live()).value);
        }
        let _null_result = rt::guard(null_result);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"null_result.tag".as_ptr(),
                c"JsonValue::IS_NULL".as_ptr(),
                &raw const (*null_result).tag,
                &JsonValue::IS_NULL,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        rt::local!(number, JsonValue);
        {
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_22, JsonParserResult);
            ParseJson(t_22.p(), {
                <basic_string<i8>>::ctor_0(t_23.p(), c"42".as_ptr(), rt::zeroed!(allocator<i8>));
                t_23.live()
            });
            JsonValue::ctor_JsonValue_ref(number, &raw mut (*t_22.live()).value);
        }
        let _number = rt::guard(number);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"number.tag".as_ptr(),
                c"JsonValue::NUMBER".as_ptr(),
                &raw const (*number).tag,
                &JsonValue::NUMBER,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_i32(
                &raw mut gtest_ar,
                c"number.ToNumber()".as_ptr(),
                c"42".as_ptr(),
                &JsonValue::ToNumber(number),
                &42,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
    }
}

pub static LanguageServerJson_TestJsonPrimitives_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerJson_TestJsonPrimitives_Test_test_info_() {
    *LanguageServerJson_TestJsonPrimitives_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2992);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJsonPrimitives".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_2992::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerJson_TestJsonPrimitives_Test>>(
                    TestFactoryImpl::<LanguageServerJson_TestJsonPrimitives_Test>::internal_new_d911d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJson_TestJsonPrimitives_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonStrings_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonStrings_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerJson_TestJsonStrings_Test),
    pub delete: unsafe fn(*mut LanguageServerJson_TestJsonStrings_Test),
    pub SetUp: unsafe fn(*mut LanguageServerJson_TestJsonStrings_Test),
    pub TearDown: unsafe fn(*mut LanguageServerJson_TestJsonStrings_Test),
    pub TestBody: unsafe fn(*mut LanguageServerJson_TestJsonStrings_Test),
    pub Setup: unsafe fn(*mut LanguageServerJson_TestJsonStrings_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerJson_TestJsonStrings_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJson_TestJsonStrings_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJson_TestJsonStrings_Test_vtable {
        destroy: LanguageServerJson_TestJsonStrings_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerJson_TestJsonStrings_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerJson_TestJsonStrings_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerJson_TestJsonStrings_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerJson_TestJsonStrings_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(basic, JsonValue);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, JsonParserResult);
            ParseJson(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"\"basic\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            JsonValue::ctor_JsonValue_ref(basic, &raw mut (*t_1.live()).value);
        }
        let _basic = rt::guard(basic);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"basic.tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*basic).tag,
                &JsonValue::STRING,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<6>(
                &raw mut gtest_ar,
                c"basic.ToString()".as_ptr(),
                c"\"basic\"".as_ptr(),
                JsonValue::ToString(basic),
                c"basic".as_ptr() as *const [i8; 6],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        rt::local!(singleQuote, JsonValue);
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, JsonParserResult);
            ParseJson(t_9.p(), {
                <basic_string<i8>>::ctor_0(t_10.p(), c"\"'\"".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            });
            JsonValue::ctor_JsonValue_ref(singleQuote, &raw mut (*t_9.live()).value);
        }
        let _singleQuote = rt::guard(singleQuote);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"singleQuote.tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*singleQuote).tag,
                &JsonValue::STRING,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<2>(
                &raw mut gtest_ar,
                c"singleQuote.ToString()".as_ptr(),
                c"\"'\"".as_ptr(),
                JsonValue::ToString(singleQuote),
                c"'".as_ptr() as *const [i8; 2],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static LanguageServerJson_TestJsonStrings_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerJson_TestJsonStrings_Test_test_info_() {
    *LanguageServerJson_TestJsonStrings_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_94cd_894cd);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestJsonStrings".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        34,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                    34,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                    34,
                ),
                __Cr_unique_ptr_94cd_894cd::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerJson_TestJsonStrings_Test>>(
                        TestFactoryImpl::<LanguageServerJson_TestJsonStrings_Test>::internal_new_43d13(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LanguageServerJson_TestJsonStrings_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonArrays_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonArrays_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerJson_TestJsonArrays_Test),
    pub delete: unsafe fn(*mut LanguageServerJson_TestJsonArrays_Test),
    pub SetUp: unsafe fn(*mut LanguageServerJson_TestJsonArrays_Test),
    pub TearDown: unsafe fn(*mut LanguageServerJson_TestJsonArrays_Test),
    pub TestBody: unsafe fn(*mut LanguageServerJson_TestJsonArrays_Test),
    pub Setup: unsafe fn(*mut LanguageServerJson_TestJsonArrays_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerJson_TestJsonArrays_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJson_TestJsonArrays_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJson_TestJsonArrays_Test_vtable {
        destroy: LanguageServerJson_TestJsonArrays_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerJson_TestJsonArrays_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerJson_TestJsonArrays_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerJson_TestJsonArrays_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerJson_TestJsonArrays_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(empty_array, JsonValue);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, JsonParserResult);
            ParseJson(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"[]".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            JsonValue::ctor_JsonValue_ref(empty_array, &raw mut (*t_1.live()).value);
        }
        let _empty_array = rt::guard(empty_array);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"empty_array.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*empty_array).tag,
                &JsonValue::ARRAY,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"empty_array.ToArray().size()".as_ptr(),
                c"(size_t)0".as_ptr(),
                &JsonArray::size(JsonValue::ToArray_const(empty_array)),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        rt::local!(number_array, JsonValue);
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, JsonParserResult);
            ParseJson(t_9.p(), {
                <basic_string<i8>>::ctor_0(t_10.p(), c"[1, 2, 3, 4]".as_ptr(), rt::zeroed!(allocator<i8>));
                t_10.live()
            });
            JsonValue::ctor_JsonValue_ref(number_array, &raw mut (*t_9.live()).value);
        }
        let _number_array = rt::guard(number_array);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"number_array.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*number_array).tag,
                &JsonValue::ARRAY,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        let array = JsonValue::ToArray_const(number_array);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"array.size()".as_ptr(),
                c"(size_t)4".as_ptr(),
                &JsonArray::size(array),
                &4,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"array[1].tag".as_ptr(),
                c"JsonValue::NUMBER".as_ptr(),
                &raw const (*JsonArray::op_index_const(array, 1)).tag,
                &JsonValue::NUMBER,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_i32(
                &raw mut gtest_ar,
                c"array[1].ToNumber()".as_ptr(),
                c"2".as_ptr(),
                &JsonValue::ToNumber(JsonArray::op_index_const(array, 1)),
                &2,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        rt::local!(string_array_object, JsonValue);
        {
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_23, JsonParserResult);
            ParseJson(t_23.p(), {
                <basic_string<i8>>::ctor_0(t_24.p(), c"[\"a\", \"b\"]".as_ptr(), rt::zeroed!(allocator<i8>));
                t_24.live()
            });
            JsonValue::ctor_JsonValue_ref(string_array_object, &raw mut (*t_23.live()).value);
        }
        let _string_array_object = rt::guard(string_array_object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"string_array_object.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*string_array_object).tag,
                &JsonValue::ARRAY,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        let string_array = JsonValue::ToArray_const(string_array_object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"string_array.size()".as_ptr(),
                c"(size_t)2".as_ptr(),
                &JsonArray::size(string_array),
                &2,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"string_array[1].tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*JsonArray::op_index_const(string_array, 1)).tag,
                &JsonValue::STRING,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<2>(
                &raw mut gtest_ar,
                c"string_array[1].ToString()".as_ptr(),
                c"\"b\"".as_ptr(),
                JsonValue::ToString(JsonArray::op_index_const(string_array, 1)),
                c"b".as_ptr() as *const [i8; 2],
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static LanguageServerJson_TestJsonArrays_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerJson_TestJsonArrays_Test_test_info_() {
    *LanguageServerJson_TestJsonArrays_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_b675_cb675);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestJsonArrays".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        44,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                    44,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                    44,
                ),
                __Cr_unique_ptr_b675_cb675::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerJson_TestJsonArrays_Test>>(
                        TestFactoryImpl::<LanguageServerJson_TestJsonArrays_Test>::internal_new_96792(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LanguageServerJson_TestJsonArrays_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonObjects_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_TestJsonObjects_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerJson_TestJsonObjects_Test),
    pub delete: unsafe fn(*mut LanguageServerJson_TestJsonObjects_Test),
    pub SetUp: unsafe fn(*mut LanguageServerJson_TestJsonObjects_Test),
    pub TearDown: unsafe fn(*mut LanguageServerJson_TestJsonObjects_Test),
    pub TestBody: unsafe fn(*mut LanguageServerJson_TestJsonObjects_Test),
    pub Setup: unsafe fn(*mut LanguageServerJson_TestJsonObjects_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerJson_TestJsonObjects_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJson_TestJsonObjects_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJson_TestJsonObjects_Test_vtable {
        destroy: LanguageServerJson_TestJsonObjects_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerJson_TestJsonObjects_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerJson_TestJsonObjects_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerJson_TestJsonObjects_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerJson_TestJsonObjects_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(empty_object, JsonValue);
        {
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, JsonParserResult);
            ParseJson(t_1.p(), {
                <basic_string<i8>>::ctor_0(t_2.p(), c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
                t_2.live()
            });
            JsonValue::ctor_JsonValue_ref(empty_object, &raw mut (*t_1.live()).value);
        }
        let _empty_object = rt::guard(empty_object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"empty_object.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*empty_object).tag,
                &JsonValue::OBJECT,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"empty_object.ToObject().size()".as_ptr(),
                c"(size_t)0".as_ptr(),
                &JsonObject::size(JsonValue::ToObject_const(empty_object)),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        rt::local!(primitive_fields, JsonValue);
        {
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_9, JsonParserResult);
            ParseJson(t_9.p(), {
                <basic_string<i8>>::ctor_0(
                    t_10.p(),
                    c"{ \"flag\": true, \"id\": 5}".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_10.live()
            });
            JsonValue::ctor_JsonValue_ref(primitive_fields, &raw mut (*t_9.live()).value);
        }
        let _primitive_fields = rt::guard(primitive_fields);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"primitive_fields.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*primitive_fields).tag,
                &JsonValue::OBJECT,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        let flag = JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<5>(
            JsonValue::ToObject_const(primitive_fields),
            c"flag".as_ptr() as *const [i8; 5],
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"flag.tag".as_ptr(),
                c"JsonValue::BOOL".as_ptr(),
                &raw const (*flag).tag,
                &JsonValue::BOOL,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(JsonValue::ToBool(flag)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"flag.ToBool()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let id = JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<3>(
            JsonValue::ToObject_const(primitive_fields),
            c"id".as_ptr() as *const [i8; 3],
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"id.tag".as_ptr(),
                c"JsonValue::NUMBER".as_ptr(),
                &raw const (*id).tag,
                &JsonValue::NUMBER,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_i32(
                &raw mut gtest_ar,
                c"id.ToNumber()".as_ptr(),
                c"5".as_ptr(),
                &JsonValue::ToNumber(id),
                &5,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_24, Message);
                    rt::temp!(t_26, AssertHelper);
                    Message::ctor(t_24.p());
                    let a_25 = t_24.live() as *const Message;
                    AssertHelper::ctor(
                        t_26.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_26.live(), a_25);
                }
            }
        }
        rt::temp!(t_27, JsonParserResult);
        let complex_fields: *const JsonValue = {
            rt::temp!(t_28, basic_string<i8>);
            ParseJson(t_27.p(), {
                <basic_string<i8>>::ctor_0(
                    t_28.p(),
                    c"{ \"array\": [], \"object\": { \"name\": \"torque\" } }".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_28.live()
            });
            &raw const (*t_27.live()).value
        };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"complex_fields.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*complex_fields).tag,
                &JsonValue::OBJECT,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        let array = JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<6>(
            JsonValue::ToObject_const(complex_fields),
            c"array".as_ptr() as *const [i8; 6],
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"array.tag".as_ptr(),
                c"JsonValue::ARRAY".as_ptr(),
                &raw const (*array).tag,
                &JsonValue::ARRAY,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"array.ToArray().size()".as_ptr(),
                c"(size_t)0".as_ptr(),
                &JsonArray::size(JsonValue::ToArray_const(array)),
                &0,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        let object = JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<7>(
            JsonValue::ToObject_const(complex_fields),
            c"object".as_ptr() as *const [i8; 7],
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"object.tag".as_ptr(),
                c"JsonValue::OBJECT".as_ptr(),
                &raw const (*object).tag,
                &JsonValue::OBJECT,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"object.ToObject().at(\"name\").tag".as_ptr(),
                c"JsonValue::STRING".as_ptr(),
                &raw const (*JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<5>(
                    JsonValue::ToObject_const(object),
                    c"name".as_ptr() as *const [i8; 5],
                ))
                .tag,
                &JsonValue::STRING,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<7>(
                &raw mut gtest_ar,
                c"object.ToObject().at(\"name\").ToString()".as_ptr(),
                c"\"torque\"".as_ptr(),
                JsonValue::ToString(JsonObject::__Cr_at_i8_array_ref_const_1162_4b537::<5>(
                    JsonValue::ToObject_const(object),
                    c"name".as_ptr() as *const [i8; 5],
                )),
                c"torque".as_ptr() as *const [i8; 7],
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_44, Message);
                    rt::temp!(t_46, AssertHelper);
                    Message::ctor(t_44.p());
                    let a_45 = t_44.live() as *const Message;
                    AssertHelper::ctor(
                        t_46.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_46.live(), a_45);
                }
            }
        }
    }
}

pub static LanguageServerJson_TestJsonObjects_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerJson_TestJsonObjects_Test_test_info_() {
    *LanguageServerJson_TestJsonObjects_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3889);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestJsonObjects".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        66,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                    66,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                    66,
                ),
                unique_ptr_3889::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerJson_TestJsonObjects_Test>>(
                        TestFactoryImpl::<LanguageServerJson_TestJsonObjects_Test>::internal_new_ab6b9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LanguageServerJson_TestJsonObjects_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_ParserError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_ParserError_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerJson_ParserError_Test),
    pub delete: unsafe fn(*mut LanguageServerJson_ParserError_Test),
    pub SetUp: unsafe fn(*mut LanguageServerJson_ParserError_Test),
    pub TearDown: unsafe fn(*mut LanguageServerJson_ParserError_Test),
    pub TestBody: unsafe fn(*mut LanguageServerJson_ParserError_Test),
    pub Setup: unsafe fn(*mut LanguageServerJson_ParserError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerJson_ParserError_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJson_ParserError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJson_ParserError_Test_vtable {
        destroy: LanguageServerJson_ParserError_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerJson_ParserError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerJson_ParserError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerJson_ParserError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerJson_ParserError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(result, JsonParserResult);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"{]".as_ptr(), rt::zeroed!(allocator<i8>));
            ParseJson(result, t_1.live());
        }
        let _result = rt::guard(result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_TorqueMessage::__Cr_has_value_const_c7ad7(
                        &raw const (*result).error.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.error.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_6.p(), {
                    HasSubstr::<31>(t_7.p(), c"Parser Error: unexpected token".as_ptr() as *const [i8; 31]);
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_6.live(), c"result.error->message".as_ptr(), &raw const (*__Cr_optional_695cf::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_op_arrow_f3827(&raw mut (*result).error)).message);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static LanguageServerJson_ParserError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerJson_ParserError_Test_test_info_() {
    *LanguageServerJson_ParserError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_781c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ParserError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                107,
            ),
            unique_ptr_781c::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LanguageServerJson_ParserError_Test>>(TestFactoryImpl::<
                        LanguageServerJson_ParserError_Test,
                    >::internal_new_c1026(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJson_ParserError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_LexerError_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerJson_LexerError_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerJson_LexerError_Test),
    pub delete: unsafe fn(*mut LanguageServerJson_LexerError_Test),
    pub SetUp: unsafe fn(*mut LanguageServerJson_LexerError_Test),
    pub TearDown: unsafe fn(*mut LanguageServerJson_LexerError_Test),
    pub TestBody: unsafe fn(*mut LanguageServerJson_LexerError_Test),
    pub Setup: unsafe fn(*mut LanguageServerJson_LexerError_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerJson_LexerError_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerJson_LexerError_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerJson_LexerError_Test_vtable {
        destroy: LanguageServerJson_LexerError_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerJson_LexerError_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerJson_LexerError_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerJson_LexerError_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerJson_LexerError_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(result, JsonParserResult);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"{ noquoteskey: null }".as_ptr(), rt::zeroed!(allocator<i8>));
            ParseJson(result, t_1.live());
        }
        let _result = rt::guard(result);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    __optional_storage_base_TorqueMessage::__Cr_has_value_const_c7ad7(
                        &raw const (*result).error.base.base.base.base.base,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_5, basic_string<i8>);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            __size_: 47,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_5.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result.error.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_5.live()
                        }),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_7, PolymorphicMatcher<HasSubstrMatcher_string>);
                rt::temp!(t_6, PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher_string>>);
                MakePredicateFormatterFromMatcher_6e65(t_6.p(), {
                    HasSubstr::<27>(t_7.p(), c"Lexer Error: unknown token".as_ptr() as *const [i8; 27]);
                    t_7.live()
                });
                PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher_string>>::internal_call_string_i8_ptr_string_ref_const_1693_1f386(&raw mut gtest_ar, t_6.live(), c"result.error->message".as_ptr(), &raw const (*__Cr_optional_695cf::<TorqueMessage, __optional_move_base_TorqueMessage_0>::__Cr_op_arrow_f3827(&raw mut (*result).error)).message);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }
}

pub static LanguageServerJson_LexerError_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerJson_LexerError_Test_test_info_() {
    *LanguageServerJson_LexerError_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1ee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerJson".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LexerError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-json-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_e1ee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerJson_LexerError_Test>>(TestFactoryImpl::<
                    LanguageServerJson_LexerError_Test,
                >::internal_new_3b640(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerJson_LexerError_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
