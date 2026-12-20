// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/dictionary-template-unittest.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_DictionaryTemplate, Local_Integer, Local_Name, Local_Number, Local_Object, Local_String_,
    Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::Maybe_bool;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{Int32, Integer, Number, String_, new_string_type};
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::DictionaryTemplate;
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::bit_cast_f64_usize;
use crate::src::common::globals::kHoleNanInt64_;
use crate::src::copies::lib::span::{span_MaybeLocal_Value, span_const_string_view};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0ecd_712_b0ecd, __Cr_unique_ptr_8462_58462, make_unique_0e91, make_unique_1045, make_unique_3080,
    make_unique_441f, make_unique_5fdf, unique_ptr_1bee, unique_ptr_2457, unique_ptr_441f, unique_ptr_d1ad,
    unique_ptr_f86c,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithContext, SuiteApiResolver_TestWithContext,
};
use crate::test_::unittests::test_utils::{TestWithContext, v8_TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub unsafe fn v8_str(isolate: *mut Isolate, x: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, x, new_string_type::kNormal, -1))
}

pub unsafe fn v8_int(isolate: *mut Isolate, x: i32) -> Local_Integer { Integer::New(isolate, x) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_vtable {
        destroy: DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let tpl = DictionaryTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_string_view::new_2(
                DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_TestBody_property_names.p(),
            ),
        );
        let mut values: [MaybeLocal_Value; 2] = {
            let mut v_1 = rt::room!([MaybeLocal_Value; 2]);
            rt::construct_array(&raw mut v_1 as *mut MaybeLocal_Value, 2usize, |e_2| *e_2 = MaybeLocal_Value::new());
            v_1
        };
        let instance = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut values),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_3, Message);
                    rt::temp!(t_6, string);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_5.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        35,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_6.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_6.live()
                        }),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::HasOwnProperty_Local_Name(
                        Local_Object::op_arrow(&raw const instance),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Name::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"a".as_ptr(),
                        )),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, string);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        37,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::HasOwnProperty_Local_Name(
                        Local_Object::op_arrow(&raw const instance),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Name::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"b".as_ptr(),
                        )),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, string);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        39,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_test_info_() {
    *DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_441f);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetPropertiesAndInstantiateWithoutValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_441f::release({
                *t_4.p() = __Cr_make_unique_0ecd_712_b0ecd();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithoutValues_Test_TestBody_property_names: rt::Const<
    [string_view; 2],
> = rt::Const::new([
    string_view { __data_: c"a".as_ptr(), __size_: 1 },
    string_view { __data_: c"b".as_ptr(), __size_: 1 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_vtable {
        destroy: DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let tpl = DictionaryTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_string_view::new_2(
                DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_TestBody_property_names.p(),
            ),
        );
        let mut values: [MaybeLocal_Value; 2] = [
            MaybeLocal_Value::new(),
            MaybeLocal_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let instance = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut values),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        50,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::HasOwnProperty_Local_Name(
                        Local_Object::op_arrow(&raw const instance),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Name::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"a".as_ptr(),
                        )),
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        52,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::HasOwnProperty_Local_Name(
                        Local_Object::op_arrow(&raw const instance),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Name::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"b".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        54,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_test_info_() {
    *DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8462_58462);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetPropertiesAndInstantiateWithSomeValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                42,
            ),
            __Cr_unique_ptr_8462_58462::release({
                *t_4.p() = make_unique_0e91();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithSomeValues_Test_TestBody_property_names: rt::Const<
    [string_view; 2],
> = rt::Const::new([
    string_view { __data_: c"a".as_ptr(), __size_: 1 },
    string_view { __data_: c"b".as_ptr(), __size_: 1 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_vtable {
        destroy: DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let tpl = DictionaryTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_string_view::new_2(
                DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_TestBody_property_names.p(),
            ),
        );
        let mut values: [MaybeLocal_Value; 2] = [
            MaybeLocal_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a_value".as_ptr(),
            )),
            MaybeLocal_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let instance = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut values),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        66,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::HasOwnProperty_Local_Name(
                        Local_Object::op_arrow(&raw const instance),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Name::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"a".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        68,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"a\")).ToChecked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::HasOwnProperty_Local_Name(
                        Local_Object::op_arrow(&raw const instance),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Name::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"b".as_ptr(),
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        70,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance->HasOwnProperty(context(), v8_str(isolate(), \"b\")).ToChecked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_test_info_() {
    *DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2457);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetPropertiesAndInstantiateWithAllValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_2457::release({
                *t_4.p() = make_unique_5fdf();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static DictionaryTemplateTest_SetPropertiesAndInstantiateWithAllValues_Test_TestBody_property_names: rt::Const<
    [string_view; 2],
> = rt::Const::new([
    string_view { __data_: c"a".as_ptr(), __size_: 1 },
    string_view { __data_: c"b".as_ptr(), __size_: 1 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test),
    pub Setup: unsafe fn(
        *mut DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_vtable {
        destroy: DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let tpl = DictionaryTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_string_view::new_2(
                DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_TestBody_property_names
                    .p(),
            ),
        );
        let kBoxedInt: i32 = 1 << 31;
        let mut values: [MaybeLocal_Value; 2] = [
            MaybeLocal_Value::new(),
            MaybeLocal_Value::new_Integer(v8_int(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                kBoxedInt,
            )),
        ];
        let instance1 = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut values),
        );
        let value1 = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const instance1),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"Int32::Cast(*value1)->Value()".as_ptr(),
                c"kBoxedInt".as_ptr(),
                &Int32::Value(Int32::Cast(Local_Value::op_deref(&raw const value1) as *mut Data)),
                &raw const kBoxedInt,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Now transition from a boxed int to a SMI.
        let kSmi: i32 = 42;
        values[1] =
            MaybeLocal_Value::new_Integer(v8_int(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate), kSmi));
        let instance2 = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut values),
        );
        let value2 = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const instance2),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"Int32::Cast(*value2)->Value()".as_ptr(),
                c"kSmi".as_ptr(),
                &Int32::Value(Int32::Cast(Local_Value::op_deref(&raw const value2) as *mut Data)),
                &raw const kSmi,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Now from SMI back to a boxed int again, just in case.
        values[1] = MaybeLocal_Value::new_Integer(v8_int(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            kBoxedInt,
        ));
        let instance3 = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut values),
        );
        let value3 = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const instance3),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"Int32::Cast(*value3)->Value()".as_ptr(),
                c"kBoxedInt".as_ptr(),
                &Int32::Value(Int32::Cast(Local_Value::op_deref(&raw const value3) as *mut Data)),
                &raw const kBoxedInt,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_test_info_() {
    *DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f86c);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestPropertyTransitionWithDifferentRepresentation".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_f86c::release({
                *t_4.p() = make_unique_441f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static DictionaryTemplateTest_TestPropertyTransitionWithDifferentRepresentation_Test_TestBody_property_names:
    rt::Const<[string_view; 2]> = rt::Const::new([
    string_view { __data_: c"q".as_ptr(), __size_: 1 },
    string_view { __data_: c"a".as_ptr(), __size_: 1 },
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_PrototypeContext_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_PrototypeContext_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test),
    pub Setup: unsafe fn(*mut DictionaryTemplateTest_PrototypeContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_PrototypeContext_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_PrototypeContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_PrototypeContext_Test_vtable {
        destroy: DictionaryTemplateTest_PrototypeContext_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_PrototypeContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_PrototypeContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_PrototypeContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_PrototypeContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let tpl = DictionaryTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_string_view::new_2(DictionaryTemplateTest_PrototypeContext_Test_TestBody_property_names.p()),
        );
        let mut fast_values: [MaybeLocal_Value; 2] = [
            MaybeLocal_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a_value".as_ptr(),
            )),
            MaybeLocal_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let mut slow_values: [MaybeLocal_Value; 2] = [
            MaybeLocal_Value::new(),
            MaybeLocal_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"b_value".as_ptr(),
            )),
        ];
        let instance1 = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_2(&raw mut fast_values),
        );
        let object1 = Object::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        let mut instance2 = Local_Object::new();
        let mut instance3 = Local_Object::new();
        let mut object2 = Local_Object::new();
        {
            let context2 = Context::New(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, context2);
            let _scope = rt::guard(&raw mut scope);
            instance2 = DictionaryTemplate::NewInstance(
                Local_DictionaryTemplate::op_arrow(&raw const tpl),
                context2,
                span_MaybeLocal_Value::new_2(&raw mut fast_values),
            );
            instance3 = DictionaryTemplate::NewInstance(
                Local_DictionaryTemplate::op_arrow(&raw const tpl),
                context2,
                span_MaybeLocal_Value::new_2(&raw mut slow_values),
            );
            object2 = Object::New(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate));
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local_Value::op_eq_Value(
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const instance1)),
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const object1)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        131,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1->GetPrototype() == object1->GetPrototype()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local_Value::op_eq_Value(
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const instance2)),
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const object2)),
                )),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        132,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2->GetPrototype() == object2->GetPrototype()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local_Value::op_eq_Value(
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const instance1)),
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const instance2)),
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        134,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1->GetPrototype() == instance2->GetPrototype()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local_Value::op_eq_Value(
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const instance2)),
                    &Object::GetPrototype(Local_Object::op_arrow(&raw const instance3)),
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        135,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2->GetPrototype() == instance3->GetPrototype()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_PrototypeContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_PrototypeContext_Test_test_info_() {
    *DictionaryTemplateTest_PrototypeContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d1ad);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrototypeContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_d1ad::release({
                *t_4.p() = make_unique_3080();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_PrototypeContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static DictionaryTemplateTest_PrototypeContext_Test_TestBody_property_names: rt::Const<[string_view; 2]> =
    rt::Const::new([
        string_view { __data_: c"a".as_ptr(), __size_: 1 },
        string_view { __data_: c"b".as_ptr(), __size_: 1 },
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_HoleNanCanonicalization_Test {
    pub base: TestWithContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DictionaryTemplateTest_HoleNanCanonicalization_Test_vtable {
    pub destroy: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub delete: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub SetUp: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub TearDown: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub TestBody: unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test),
    pub Setup:
        unsafe fn(*mut DictionaryTemplateTest_HoleNanCanonicalization_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DictionaryTemplateTest_HoleNanCanonicalization_Test_VTABLE: rt::Const<(
    rt::VTable<DictionaryTemplateTest_HoleNanCanonicalization_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DictionaryTemplateTest_HoleNanCanonicalization_Test_vtable {
        destroy: DictionaryTemplateTest_HoleNanCanonicalization_Test::dtor,
        delete: |p0| unsafe {
            DictionaryTemplateTest_HoleNanCanonicalization_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DictionaryTemplateTest_HoleNanCanonicalization_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DictionaryTemplateTest_HoleNanCanonicalization_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithContext::ctor(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) =
            &raw const DictionaryTemplateTest_HoleNanCanonicalization_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _handle_scope =
            rt::scoped(HandleScope::new(v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate)));
        let tpl = DictionaryTemplate::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            span_const_string_view::new_1(
                DictionaryTemplateTest_HoleNanCanonicalization_Test_TestBody_property_names.p(),
            ),
        );
        // 1. Create first instance with a normal double to seed the map cache with
        // double representation and const property details.
        let mut values1: [MaybeLocal_Value; 1] = [MaybeLocal_Value::new_Number(Number::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            1.25,
        ))];
        let instance1 = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_1(&raw mut values1),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance1.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        149,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance1.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // 2. Create second instance reusing cached map with the hole-NaN bit pattern.
        let hole_nan = bit_cast_f64_usize(kHoleNanInt64_.p());
        let mut values2: [MaybeLocal_Value; 1] = [MaybeLocal_Value::new_Number(Number::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            hole_nan,
        ))];
        let instance2 = DictionaryTemplate::NewInstance(
            Local_DictionaryTemplate::op_arrow(&raw const tpl),
            TestWithContext::context(this as *const TestWithContext),
            span_MaybeLocal_Value::new_1(&raw mut values2),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(instance2.base.base.IsEmpty()),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, string);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        155,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"instance2.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let value2 = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const instance2),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Value::IsNumber(Local_Value::op_arrow(
                    &raw const value2,
                ))),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, string);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        159,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"value2->IsNumber()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        let val2 = Number::Value(Local_Number::op_arrow(&value2.As_Number()));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(isnan_f64(val2)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, string);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        161,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"std::isnan(val2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Maybe_bool::ToChecked(
                    &Object::Set_Local_Context_Local_Value_Local_Value(
                        Local_Object::op_arrow(&raw const instance2),
                        TestWithContext::context(this as *const TestWithContext),
                        Local_Value::new_String_(v8_str(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            c"a".as_ptr(),
                        )),
                        Local_Value::new_Number(Number::New(
                            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                            42.5,
                        )),
                    ),
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, string);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        167,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"instance2 ->Set(context(), v8_str(isolate(), \"a\"), v8::Number::New(isolate(), 42.5)) .ToChecked()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let value2_mutated = MaybeLocal_Value::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
            Local_Object::op_arrow(&raw const instance2),
            TestWithContext::context(this as *const TestWithContext),
            Local_Value::new_String_(v8_str(
                v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                c"a".as_ptr(),
            )),
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"value2_mutated.As<v8::Number>()->Value()".as_ptr(),
                c"42.5".as_ptr(),
                &Number::Value(Local_Number::op_arrow(&value2_mutated.As_Number())),
                &42.5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static DictionaryTemplateTest_HoleNanCanonicalization_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DictionaryTemplateTest_HoleNanCanonicalization_Test_test_info_() {
    *DictionaryTemplateTest_HoleNanCanonicalization_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1bee);
        string::ctor_0(t_1.p(), c"DictionaryTemplateTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HoleNanCanonicalization".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            GetTypeId_TestWithContext(),
            SuiteApiResolver_TestWithContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver_TestWithContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/dictionary-template-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_1bee::release({
                *t_4.p() = make_unique_1045();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DictionaryTemplateTest_HoleNanCanonicalization_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithContext::dtor(this as *mut TestWithContext); }
}

pub static DictionaryTemplateTest_HoleNanCanonicalization_Test_TestBody_property_names: rt::Const<[string_view; 1]> =
    rt::Const::new([string_view { __data_: c"a".as_ptr(), __size_: 1 }]);
