// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/context-unittest.cc

use std::ptr;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{Number, String};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrContextTestHasTemplateLiteralObjectBasicTest, UniquePtrContextTestHasTemplateLiteralObjectTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTestHasTemplateLiteralObjectBasicTest {
    pub base: TestWithIsolate,
}

impl ContextTestHasTemplateLiteralObjectBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            ptr::null_mut(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, ptr::null_mut()),
            ptr::null_mut(),
            DeserializeContextDataCallback::new(None, ptr::null_mut()),
            DeserializeAPIWrapperCallback::new(None, ptr::null_mut()),
        );
        rt::object!(scope = ContextScope::construct(context));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context),
                        Local::from_local_number(Number::make_i32(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            1
                        ))
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        20,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context->HasTemplateLiteralObject(v8::Number::New(isolate(), 1))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context),
                        Local::from_local(String::empty(TestWithIsolate::isolate(this as *const TestWithIsolate)))
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        21,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context->HasTemplateLiteralObject(v8::String::Empty(isolate()))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context),
                        Local::from_local_array(Array::make(
                            TestWithIsolate::isolate(this as *const TestWithIsolate),
                            10
                        ))
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        23,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context->HasTemplateLiteralObject(v8::Array::New(isolate(), 10))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"ContextTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HasTemplateLiteralObjectBasic".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/api/context-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 16)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/context-unittest.cc".as_ptr(), 16), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/context-unittest.cc".as_ptr(), 16), UniquePtrContextTestHasTemplateLiteralObjectBasicTest::release(&mut rt::scoped(make_unique::<_, UniquePtrContextTestHasTemplateLiteralObjectBasicTest>(TestFactoryImpl::<ContextTestHasTemplateLiteralObjectBasicTest>::new_context_test_has_template_literal_object_basic_test())).0) as *mut TestFactoryBase)
    };
}

impl ContextTestHasTemplateLiteralObjectBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTestHasTemplateLiteralObjectBasicTestVtable {
    pub destroy: unsafe fn(*mut ContextTestHasTemplateLiteralObjectBasicTest),
    pub delete: unsafe fn(*mut ContextTestHasTemplateLiteralObjectBasicTest),
    pub set_up: unsafe fn(*mut ContextTestHasTemplateLiteralObjectBasicTest),
    pub tear_down: unsafe fn(*mut ContextTestHasTemplateLiteralObjectBasicTest),
    pub test_body: unsafe fn(*mut ContextTestHasTemplateLiteralObjectBasicTest),
    pub setup: unsafe fn(*mut ContextTestHasTemplateLiteralObjectBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<ContextTestHasTemplateLiteralObjectBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ContextTestHasTemplateLiteralObjectBasicTestVtable {
        destroy: ContextTestHasTemplateLiteralObjectBasicTest::destroy,
        delete: |p0| unsafe {
            ContextTestHasTemplateLiteralObjectBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ContextTestHasTemplateLiteralObjectBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTestHasTemplateLiteralObjectTest {
    pub base: TestWithIsolate,
}

impl ContextTestHasTemplateLiteralObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let source: *const i8 =
            c"\n    function ret(literal) {\n      return literal;\n    };\n    ret`one_${'two'}_three`;\n  ".as_ptr();
        let other_object1_source: *const i8 = c"\n    Object.freeze(\n      Object.defineProperty(['one_', '_three'], 'raw', {\n        value: ['asdf'],\n        writable: false,\n        enumerable: false,\n        configurable: false,\n      })\n    );\n  ".as_ptr();
        let other_object2_source: *const i8 = c"\n    Object.freeze(\n      Object.defineProperty(['one_', '_three'], 'raw', {\n        get() { return ['asdf']; },\n        enumerable: false,\n        configurable: false,\n      })\n    );\n  ".as_ptr();
        let context1 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            ptr::null_mut(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, ptr::null_mut()),
            ptr::null_mut(),
            DeserializeContextDataCallback::new(None, ptr::null_mut()),
            DeserializeAPIWrapperCallback::new(None, ptr::null_mut()),
        );
        let template_literal1: Local<Value>;
        let template_literal1_2: Local<Value>;
        let other_object1_ctx1: Local<Value>;
        let other_object2_ctx1: Local<Value>;
        {
            rt::object!(scope = ContextScope::construct(context1));
            let script = MaybeLocal::<Script>::to_local_checked_script(&mut Script::compile(
                context1,
                TestWithIsolate::new_string(this as *mut TestWithIsolate, source),
                ptr::null_mut(),
            ));
            template_literal1 = MaybeLocal::<Value>::to_local_checked_value(&mut Script::run(
                Local::arrow(&raw const script),
                context1,
            ));
            template_literal1_2 = MaybeLocal::<Value>::to_local_checked_value(&mut Script::run(
                Local::arrow(&raw const script),
                context1,
            ));
            other_object1_ctx1 =
                TestWithIsolate::run_js_context(this as *mut TestWithIsolate, context1, other_object1_source);
            other_object2_ctx1 =
                TestWithIsolate::run_js_context(this as *mut TestWithIsolate, context1, other_object2_source);
        }
        let context2 = Context::make(
            TestWithIsolate::isolate(this as *const TestWithIsolate),
            ptr::null_mut(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, ptr::null_mut()),
            ptr::null_mut(),
            DeserializeContextDataCallback::new(None, ptr::null_mut()),
            DeserializeAPIWrapperCallback::new(None, ptr::null_mut()),
        );
        let template_literal2: Local<Value>;
        let other_object1_ctx2: Local<Value>;
        let other_object2_ctx2: Local<Value>;
        {
            rt::object!(scope = ContextScope::construct(context2));
            template_literal2 = TestWithIsolate::run_js_context(this as *mut TestWithIsolate, context2, source);
            other_object1_ctx2 =
                TestWithIsolate::run_js_context(this as *mut TestWithIsolate, context2, other_object1_source);
            other_object2_ctx2 =
                TestWithIsolate::run_js_context(this as *mut TestWithIsolate, context1, other_object2_source);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        template_literal1
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        79,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(templateLiteral1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        template_literal1_2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        80,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(templateLiteral1_2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        template_literal2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        81,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(templateLiteral2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        template_literal1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        83,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(templateLiteral1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        template_literal1_2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        84,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(templateLiteral1_2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        template_literal2
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        85,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(templateLiteral2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        // Neither otherObject is a template object
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        other_object1_ctx1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        88,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject1_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        other_object2_ctx1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        89,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject2_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        other_object1_ctx2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        90,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject1_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context1),
                        other_object1_ctx1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        91,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context1->HasTemplateLiteralObject(otherObject1_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        other_object2_ctx1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        92,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject2_ctx1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        other_object1_ctx2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        93,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject1_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        other_object2_ctx2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        94,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject2_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Context::has_template_literal_object(
                        Local::arrow(&raw const context2),
                        other_object2_ctx2
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/api/context-unittest.cc"),
                        95,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"context2->HasTemplateLiteralObject(otherObject2_ctx2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_context_test_has_template_literal_object_test_test_info() {
    *CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"ContextTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"HasTemplateLiteralObject".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/api/context-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 26)).0, get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/context-unittest.cc".as_ptr(), 26), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/context-unittest.cc".as_ptr(), 26), UniquePtrContextTestHasTemplateLiteralObjectTest::release(&mut rt::scoped(make_unique::<_, UniquePtrContextTestHasTemplateLiteralObjectTest>(TestFactoryImpl::<ContextTestHasTemplateLiteralObjectTest>::new_context_test_has_template_literal_object_test())).0) as *mut TestFactoryBase)
    };
}

impl ContextTestHasTemplateLiteralObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
        *(this as *mut *const rt::Table) = rt::table!(CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(this as *mut TestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTestHasTemplateLiteralObjectTestVtable {
    pub destroy: unsafe fn(*mut ContextTestHasTemplateLiteralObjectTest),
    pub delete: unsafe fn(*mut ContextTestHasTemplateLiteralObjectTest),
    pub set_up: unsafe fn(*mut ContextTestHasTemplateLiteralObjectTest),
    pub tear_down: unsafe fn(*mut ContextTestHasTemplateLiteralObjectTest),
    pub test_body: unsafe fn(*mut ContextTestHasTemplateLiteralObjectTest),
    pub setup: unsafe fn(*mut ContextTestHasTemplateLiteralObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<ContextTestHasTemplateLiteralObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ContextTestHasTemplateLiteralObjectTestVtable {
        destroy: ContextTestHasTemplateLiteralObjectTest::destroy,
        delete: |p0| unsafe {
            ContextTestHasTemplateLiteralObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ContextTestHasTemplateLiteralObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
