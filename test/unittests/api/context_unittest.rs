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
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_isolate_scope_mixin;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false, assert_false_2, assert_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTestHasTemplateLiteralObjectBasicTest {
    pub base: TestWithIsolate,
}

rt::derives!(ContextTestHasTemplateLiteralObjectBasicTest, base: TestWithIsolate);

impl ContextTestHasTemplateLiteralObjectBasicTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(scope = ContextScope::construct(context));
        assert_false!(
            context.has_template_literal_object(Local::from_local_number(Number::make_i32(self.isolate(), 1))),
            c"../../test/unittests/api/context-unittest.cc",
            c"context->HasTemplateLiteralObject(v8::Number::New(isolate(), 1))",
            20
        );
        assert_false!(
            context.has_template_literal_object(Local::from_local(String::empty(self.isolate()))),
            c"../../test/unittests/api/context-unittest.cc",
            c"context->HasTemplateLiteralObject(v8::String::Empty(isolate()))",
            21
        );
        assert_false_2!(
            context.has_template_literal_object(Local::from_local_array(Array::make(self.isolate(), 10))),
            c"../../test/unittests/api/context-unittest.cc",
            c"context->HasTemplateLiteralObject(v8::Array::New(isolate(), 10))",
            23
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ContextTest".p(), rt::zeroed!(allocator<i8>))).0), c"HasTemplateLiteralObjectBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/context-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 16)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/context-unittest.cc".p(), 16), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/context-unittest.cc".p(), 16), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrContextTestHasTemplateLiteralObjectBasicTest>(TestFactoryImpl::<ContextTestHasTemplateLiteralObjectBasicTest>::new_context_test_has_template_literal_object_basic_test())).0).release().cast())
    };
}

impl ContextTestHasTemplateLiteralObjectBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextTestHasTemplateLiteralObjectTest {
    pub base: TestWithIsolate,
}

rt::derives!(ContextTestHasTemplateLiteralObjectTest, base: TestWithIsolate);

impl ContextTestHasTemplateLiteralObjectTest {
    pub unsafe fn test_body(&self) {
        let source =
            c"\n    function ret(literal) {\n      return literal;\n    };\n    ret`one_${'two'}_three`;\n  ".p();
        let other_object1_source = c"\n    Object.freeze(\n      Object.defineProperty(['one_', '_three'], 'raw', {\n        value: ['asdf'],\n        writable: false,\n        enumerable: false,\n        configurable: false,\n      })\n    );\n  ".p();
        let other_object2_source = c"\n    Object.freeze(\n      Object.defineProperty(['one_', '_three'], 'raw', {\n        get() { return ['asdf']; },\n        enumerable: false,\n        configurable: false,\n      })\n    );\n  ".p();
        let context1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let template_literal1: Local<Value>;
        let template_literal1_2: Local<Value>;
        let other_object1_ctx1: Local<Value>;
        let other_object2_ctx1: Local<Value>;
        {
            rt::object!(scope = ContextScope::construct(context1));
            let script =
                Ptr::to(&mut Script::compile(context1, self.new_string(source), Ptr::null())).to_local_checked();
            template_literal1 = Ptr::to(&mut script.run(context1)).to_local_checked();
            template_literal1_2 = Ptr::to(&mut script.run(context1)).to_local_checked();
            other_object1_ctx1 = self.run_js_context(context1, other_object1_source);
            other_object2_ctx1 = self.run_js_context(context1, other_object2_source);
        }
        let context2 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let template_literal2: Local<Value>;
        let other_object1_ctx2: Local<Value>;
        let other_object2_ctx2: Local<Value>;
        {
            rt::object!(scope = ContextScope::construct(context2));
            template_literal2 = self.run_js_context(context2, source);
            other_object1_ctx2 = self.run_js_context(context2, other_object1_source);
            other_object2_ctx2 = self.run_js_context(context1, other_object2_source);
        }
        assert_true!(
            context1.has_template_literal_object(template_literal1),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(templateLiteral1)",
            79
        );
        assert_true!(
            context1.has_template_literal_object(template_literal1_2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(templateLiteral1_2)",
            80
        );
        assert_false!(
            context1.has_template_literal_object(template_literal2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(templateLiteral2)",
            81
        );
        assert_false!(
            context2.has_template_literal_object(template_literal1),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(templateLiteral1)",
            83
        );
        assert_false!(
            context2.has_template_literal_object(template_literal1_2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(templateLiteral1_2)",
            84
        );
        assert_true!(
            context2.has_template_literal_object(template_literal2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(templateLiteral2)",
            85
        );
        // Neither otherObject is a template object
        assert_false!(
            context1.has_template_literal_object(other_object1_ctx1),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(otherObject1_ctx1)",
            88
        );
        assert_false!(
            context1.has_template_literal_object(other_object2_ctx1),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(otherObject2_ctx1)",
            89
        );
        assert_false!(
            context1.has_template_literal_object(other_object1_ctx2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(otherObject1_ctx2)",
            90
        );
        assert_false!(
            context1.has_template_literal_object(other_object1_ctx1),
            c"../../test/unittests/api/context-unittest.cc",
            c"context1->HasTemplateLiteralObject(otherObject1_ctx1)",
            91
        );
        assert_false!(
            context2.has_template_literal_object(other_object2_ctx1),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(otherObject2_ctx1)",
            92
        );
        assert_false!(
            context2.has_template_literal_object(other_object1_ctx2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(otherObject1_ctx2)",
            93
        );
        assert_false!(
            context2.has_template_literal_object(other_object2_ctx2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(otherObject2_ctx2)",
            94
        );
        assert_false_2!(
            context2.has_template_literal_object(other_object2_ctx2),
            c"../../test/unittests/api/context-unittest.cc",
            c"context2->HasTemplateLiteralObject(otherObject2_ctx2)",
            95
        );
    }
}

pub static CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_context_test_has_template_literal_object_test_test_info() {
    *CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ContextTest".p(), rt::zeroed!(allocator<i8>))).0), c"HasTemplateLiteralObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/context-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_test_with_isolate_with_isolate_scope_mixin(), SuiteApiResolver::<TestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/api/context-unittest.cc".p(), 26), SuiteApiResolver::<TestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/api/context-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrContextTestHasTemplateLiteralObjectTest>(TestFactoryImpl::<ContextTestHasTemplateLiteralObjectTest>::new_context_test_has_template_literal_object_test())).0).release().cast())
    };
}

impl ContextTestHasTemplateLiteralObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(CONTEXT_TEST_HAS_TEMPLATE_LITERAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
