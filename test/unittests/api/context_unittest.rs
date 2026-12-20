// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/context-unittest.cc

use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_local_handle::{
    Local_Context, Local_Value, MaybeLocal_ObjectTemplate, MaybeLocal_Value, v8_Local_Script_c65f6,
    v8_MaybeLocal_Script_d6e5f,
};
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_primitive::{Number, String_};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    make_unique_4179, make_unique_80ce, unique_ptr_0bd8, unique_ptr_eda8,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    internal_GetTypeId_TestWithIsolate_417_8eb79, internal_SuiteApiResolver_TestWithIsolate_cab0e,
};
use crate::test_::unittests::test_utils::v8_TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTest_HasTemplateLiteralObjectBasic_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTest_HasTemplateLiteralObjectBasic_Test_vtable {
    pub destroy: unsafe fn(*mut ContextTest_HasTemplateLiteralObjectBasic_Test),
    pub delete: unsafe fn(*mut ContextTest_HasTemplateLiteralObjectBasic_Test),
    pub SetUp: unsafe fn(*mut ContextTest_HasTemplateLiteralObjectBasic_Test),
    pub TearDown: unsafe fn(*mut ContextTest_HasTemplateLiteralObjectBasic_Test),
    pub TestBody: unsafe fn(*mut ContextTest_HasTemplateLiteralObjectBasic_Test),
    pub Setup:
        unsafe fn(*mut ContextTest_HasTemplateLiteralObjectBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ContextTest_HasTemplateLiteralObjectBasic_Test_VTABLE: rt::Const<(
    rt::VTable<ContextTest_HasTemplateLiteralObjectBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContextTest_HasTemplateLiteralObjectBasic_Test_vtable {
        destroy: ContextTest_HasTemplateLiteralObjectBasic_Test::dtor,
        delete: |p0| unsafe {
            ContextTest_HasTemplateLiteralObjectBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ContextTest_HasTemplateLiteralObjectBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ContextTest_HasTemplateLiteralObjectBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ContextTest_HasTemplateLiteralObjectBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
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
        Context_Scope::ctor(&raw mut scope, context);
        let _scope = rt::guard(&raw mut scope);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context),
                    Local_Value::new_Number(Number::New_i32(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        1,
                    )),
                )),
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        20,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context->HasTemplateLiteralObject(v8::Number::New(isolate(), 1))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context),
                    Local_Value::new_String_(String_::Empty(v8_TestWithIsolate::isolate(
                        this as *const v8_TestWithIsolate,
                    ))),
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        21,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context->HasTemplateLiteralObject(v8::String::Empty(isolate()))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context),
                    Local_Value::new_Array(Array::New(
                        v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
                        10,
                    )),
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        23,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context->HasTemplateLiteralObject(v8::Array::New(isolate(), 10))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
    }
}

pub static ContextTest_HasTemplateLiteralObjectBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ContextTest_HasTemplateLiteralObjectBasic_Test_test_info_() {
    *ContextTest_HasTemplateLiteralObjectBasic_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bd8);
        string::ctor_0(t_1.p(), c"ContextTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasTemplateLiteralObjectBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/context-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    16,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/context-unittest.cc".as_ptr(),
                16,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/context-unittest.cc".as_ptr(),
                16,
            ),
            unique_ptr_0bd8::release({
                *t_4.p() = make_unique_4179();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ContextTest_HasTemplateLiteralObjectBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTest_HasTemplateLiteralObject_Test {
    pub base: v8_TestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTest_HasTemplateLiteralObject_Test_vtable {
    pub destroy: unsafe fn(*mut ContextTest_HasTemplateLiteralObject_Test),
    pub delete: unsafe fn(*mut ContextTest_HasTemplateLiteralObject_Test),
    pub SetUp: unsafe fn(*mut ContextTest_HasTemplateLiteralObject_Test),
    pub TearDown: unsafe fn(*mut ContextTest_HasTemplateLiteralObject_Test),
    pub TestBody: unsafe fn(*mut ContextTest_HasTemplateLiteralObject_Test),
    pub Setup: unsafe fn(*mut ContextTest_HasTemplateLiteralObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ContextTest_HasTemplateLiteralObject_Test_VTABLE: rt::Const<(
    rt::VTable<ContextTest_HasTemplateLiteralObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContextTest_HasTemplateLiteralObject_Test_vtable {
        destroy: ContextTest_HasTemplateLiteralObject_Test::dtor,
        delete: |p0| unsafe {
            ContextTest_HasTemplateLiteralObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ContextTest_HasTemplateLiteralObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ContextTest_HasTemplateLiteralObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        v8_TestWithIsolate::ctor(this as *mut v8_TestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const ContextTest_HasTemplateLiteralObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let source: *const i8 =
            c"\n    function ret(literal) {\n      return literal;\n    };\n    ret`one_${'two'}_three`;\n  ".as_ptr();
        let otherObject1Source: *const i8 = c"\n    Object.freeze(\n      Object.defineProperty(['one_', '_three'], 'raw', {\n        value: ['asdf'],\n        writable: false,\n        enumerable: false,\n        configurable: false,\n      })\n    );\n  ".as_ptr();
        let otherObject2Source: *const i8 = c"\n    Object.freeze(\n      Object.defineProperty(['one_', '_three'], 'raw', {\n        get() { return ['asdf']; },\n        enumerable: false,\n        configurable: false,\n      })\n    );\n  ".as_ptr();
        let context1 = Context::New(
            v8_TestWithIsolate::isolate(this as *const v8_TestWithIsolate),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut templateLiteral1 = Local_Value::new();
        let mut templateLiteral1_2 = Local_Value::new();
        let mut otherObject1_ctx1 = Local_Value::new();
        let mut otherObject2_ctx1 = Local_Value::new();
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, context1);
            let _scope = rt::guard(&raw mut scope);
            let script = v8_MaybeLocal_Script_d6e5f::ToLocalChecked(&mut Script::Compile(
                context1,
                v8_TestWithIsolate::NewString(this as *mut v8_TestWithIsolate, source),
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            templateLiteral1 = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context1,
            ));
            templateLiteral1_2 = MaybeLocal_Value::ToLocalChecked(&mut Script::Run(
                v8_Local_Script_c65f6::op_arrow(&raw const script),
                context1,
            ));
            otherObject1_ctx1 = v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                context1,
                otherObject1Source,
            );
            otherObject2_ctx1 = v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                context1,
                otherObject2Source,
            );
        }
        let mut templateLiteral2 = Local_Value::new();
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
        let mut otherObject1_ctx2 = Local_Value::new();
        let mut otherObject2_ctx2 = Local_Value::new();
        {
            let mut scope = rt::room!(Context_Scope);
            Context_Scope::ctor(&raw mut scope, context2);
            let _scope_2 = rt::guard(&raw mut scope);
            templateLiteral2 =
                v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(this as *mut v8_TestWithIsolate, context2, source);
            otherObject1_ctx2 = v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                context2,
                otherObject1Source,
            );
            otherObject2_ctx2 = v8_TestWithIsolate::RunJS_Local_Context_i8_ptr(
                this as *mut v8_TestWithIsolate,
                context1,
                otherObject2Source,
            );
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    templateLiteral1,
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        79,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(templateLiteral1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    templateLiteral1_2,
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        80,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(templateLiteral1_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    templateLiteral2,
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        81,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(templateLiteral2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    templateLiteral1,
                )),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        83,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(templateLiteral1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    templateLiteral1_2,
                )),
                expected_result: false,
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
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        84,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(templateLiteral1_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    templateLiteral2,
                )),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, string);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        85,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(templateLiteral2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    otherObject1_ctx1,
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, string);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        88,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject1_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    otherObject2_ctx1,
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, string);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        89,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject2_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    otherObject1_ctx2,
                )),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, string);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        90,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject1_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context1),
                    otherObject1_ctx1,
                )),
                expected_result: false,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_40, string);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_39.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        91,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject1_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    otherObject2_ctx1,
                )),
                expected_result: false,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_44, string);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_43.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        92,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject2_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    otherObject1_ctx2,
                )),
                expected_result: false,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_48, string);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_47.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        93,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject1_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    otherObject2_ctx2,
                )),
                expected_result: false,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_52, string);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_51.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        94,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject2_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_52.live()
                        }),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Context::HasTemplateLiteralObject(
                    Local_Context::op_arrow(&raw const context2),
                    otherObject2_ctx2,
                )),
                expected_result: false,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_56, string);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_55.p(),
                        TestPartResult::kFatalFailure,
                        string_view { __data_: c"../../test/unittests/api/context-unittest.cc".as_ptr(), __size_: 44 },
                        95,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_56.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject2_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_56.live()
                        }),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
                return;
            }
        }
    }
}

pub static ContextTest_HasTemplateLiteralObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ContextTest_HasTemplateLiteralObject_Test_test_info_() {
    *ContextTest_HasTemplateLiteralObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_eda8);
        string::ctor_0(t_1.p(), c"ContextTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HasTemplateLiteralObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/context-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            internal_GetTypeId_TestWithIsolate_417_8eb79(),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetSetUpCaseOrSuite(
                c"../../test/unittests/api/context-unittest.cc".as_ptr(),
                26,
            ),
            internal_SuiteApiResolver_TestWithIsolate_cab0e::GetTearDownCaseOrSuite(
                c"../../test/unittests/api/context-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_eda8::release({
                *t_4.p() = make_unique_80ce();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ContextTest_HasTemplateLiteralObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { v8_TestWithIsolate::dtor(this as *mut v8_TestWithIsolate); }
}
