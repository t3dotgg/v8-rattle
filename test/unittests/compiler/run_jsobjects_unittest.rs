// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsobjects-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrRunJSObjectsTestArgumentsMappedTest, UniquePtrRunJSObjectsTestArgumentsRestTest,
    UniquePtrRunJSObjectsTestArgumentsUnmappedTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{is_js_array, is_js_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::JSAny;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsMappedTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSObjectsTestArgumentsMappedTest, base: TestWithContext);

impl RunJSObjectsTestArgumentsMappedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { return arguments; })".p(),
                0
            )
        );
        let arguments = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(
            t.call_with_arg1_object_handle_object_object(
                t.new_number(19.0),
                t.new_number(23.0),
                t.new_number(42.0),
                t.new_number(65.0),
            )
            .to_handle_checked_2(),
        ));
        check!(
            is_js_object(arguments.deref().base) && !is_js_array(arguments.deref().base),
            c"IsJSObject(*arguments) && !IsJSArray(*arguments)"
        );
        check!(
            cast::<JSObject, JSAny, _, Tagged<JSObject>>(arguments.deref()).has_sloppy_arguments_elements(),
            c"Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = <DirectHandle<String>>::from_handle_internalized_string(t.isolate.factory().length_string());
        let length = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(t.isolate, arguments, DirectHandle::from_direct_handle(l))
                .to_handle_checked_2(),
        );
        let _cmp = 4.0 == Object::number_value_object(length.deref_object());
        rt::check!(_cmp, v8_fatal, c"4 == Object::NumberValue(*length)");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSObjectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArgumentsMapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 18)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(), 18), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(), 18), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSObjectsTestArgumentsMappedTest>(TestFactoryImpl::<RunJSObjectsTestArgumentsMappedTest>::new_run_js_objects_test_arguments_mapped_test())).0).release().cast())
    };
}

impl RunJSObjectsTestArgumentsMappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OBJECTS_TEST_ARGUMENTS_MAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsMappedTestVtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub delete: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub set_up: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub tear_down: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub test_body: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest),
    pub setup: unsafe fn(*mut RunJSObjectsTestArgumentsMappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_MAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTestArgumentsMappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSObjectsTestArgumentsMappedTestVtable {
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
pub struct RunJSObjectsTestArgumentsUnmappedTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSObjectsTestArgumentsUnmappedTest, base: TestWithContext);

impl RunJSObjectsTestArgumentsUnmappedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a) { 'use strict'; return arguments; })".p(),
                0
            )
        );
        let arguments = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(
            t.call_with_arg1_object_handle_object_object(
                t.new_number(19.0),
                t.new_number(23.0),
                t.new_number(42.0),
                t.new_number(65.0),
            )
            .to_handle_checked_2(),
        ));
        check!(
            is_js_object(arguments.deref().base) && !is_js_array(arguments.deref().base),
            c"IsJSObject(*arguments) && !IsJSArray(*arguments)"
        );
        check!(
            !cast::<JSObject, JSAny, _, Tagged<JSObject>>(arguments.deref()).has_sloppy_arguments_elements(),
            c"!Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = <DirectHandle<String>>::from_handle_internalized_string(t.isolate.factory().length_string());
        let length = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(t.isolate, arguments, DirectHandle::from_direct_handle(l))
                .to_handle_checked_2(),
        );
        let _cmp = 4.0 == Object::number_value_object(length.deref_object());
        rt::check!(_cmp, v8_fatal, c"4 == Object::NumberValue(*length)");
    }
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_objects_test_arguments_unmapped_test_test_info() {
    *RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSObjectsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ArgumentsUnmapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 32)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(), 32), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(), 32), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSObjectsTestArgumentsUnmappedTest>(TestFactoryImpl::<RunJSObjectsTestArgumentsUnmappedTest>::new_run_js_objects_test_arguments_unmapped_test())).0).release().cast())
    };
}

impl RunJSObjectsTestArgumentsUnmappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsUnmappedTestVtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub delete: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub set_up: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub tear_down: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub test_body: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest),
    pub setup: unsafe fn(*mut RunJSObjectsTestArgumentsUnmappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_UNMAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTestArgumentsUnmappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSObjectsTestArgumentsUnmappedTestVtable {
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
pub struct RunJSObjectsTestArgumentsRestTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSObjectsTestArgumentsRestTest, base: TestWithContext);

impl RunJSObjectsTestArgumentsRestTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a, ...args) { return args; })".p(),
                0
            )
        );
        let arguments = DirectHandle::<JSAny, Handle<JSAny>>::from_handle(cast::<JSAny, Object, _, Handle<JSAny>>(
            t.call_with_arg1_object_handle_object_object(
                t.new_number(19.0),
                t.new_number(23.0),
                t.new_number(42.0),
                t.new_number(65.0),
            )
            .to_handle_checked_2(),
        ));
        check!(
            is_js_object(arguments.deref().base) && is_js_array(arguments.deref().base),
            c"IsJSObject(*arguments) && IsJSArray(*arguments)"
        );
        check!(
            !cast::<JSObject, JSAny, _, Tagged<JSObject>>(arguments.deref()).has_sloppy_arguments_elements(),
            c"!Cast<JSObject>(*arguments)->HasSloppyArgumentsElements()"
        );
        let l = <DirectHandle<String>>::from_handle_internalized_string(t.isolate.factory().length_string());
        let length = DirectHandle::<Object, Handle<Object>>::from_handle(
            Object::get_property_isolate(t.isolate, arguments, DirectHandle::from_direct_handle(l))
                .to_handle_checked_2(),
        );
        let _cmp = 3.0 == Object::number_value_object(length.deref_object());
        rt::check!(_cmp, v8_fatal, c"3 == Object::NumberValue(*length)");
    }
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_objects_test_arguments_rest_test_test_info() {
    *RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSObjectsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ArgumentsRest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    47,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(),
                47,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsobjects-unittest.cc".p(),
                47,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSObjectsTestArgumentsRestTest>(
                    TestFactoryImpl::<RunJSObjectsTestArgumentsRestTest>::new_run_js_objects_test_arguments_rest_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSObjectsTestArgumentsRestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSObjectsTestArgumentsRestTestVtable {
    pub destroy: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub delete: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub set_up: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub tear_down: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub test_body: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest),
    pub setup: unsafe fn(*mut RunJSObjectsTestArgumentsRestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_OBJECTS_TEST_ARGUMENTS_REST_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSObjectsTestArgumentsRestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSObjectsTestArgumentsRestTestVtable {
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
