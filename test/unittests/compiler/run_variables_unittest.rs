// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-variables-unittest.cc

use std::ptr;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{NewStringType, String};
use crate::include::v8_script::Script;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrRunVariablesTestContextLoadVariablesTest, UniquePtrRunVariablesTestContextStoreVariablesTest,
    UniquePtrRunVariablesTestSelfReferenceVariableTest, UniquePtrRunVariablesTestStackLoadVariablesTest,
    UniquePtrRunVariablesTestStackStoreVariablesTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::src::api::api::Utils;
use crate::src::base::strings::snprintf;
use crate::src::execution::isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::utils::utils::printf;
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

pub unsafe fn compile_run(isolate: Ptr<Isolate>, source: Ptr<i8>) -> Local<Value> {
    let context = isolate.get_current_context();
    let script = Ptr::to(&mut Script::compile(
        context,
        Ptr::to(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)).to_local_checked(),
        Ptr::null(),
    ))
    .to_local_checked();
    Ptr::to(&mut script.run(context)).to_local_checked()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCase {
    pub code: string_view,
    pub expected_truthy: string_view,
    pub expected_falsy: string_view,
}

pub static THROWS: rt::Const<string_view> = rt::Const::new(string_view::of(c"throws"));

pub static LOAD_TESTS: rt::Const<array<TestCase, 11>> = rt::Const::new(array::<TestCase, 11> {
    __elems: [
        TestCase {
            code: string_view::of(c"var x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"var x = (r = x)"),
            expected_truthy: string_view::of(c"undefined"),
            expected_falsy: string_view::of(c"undefined"),
        },
        TestCase {
            code: string_view::of(c"var x = (a?1:2); r = x"),
            expected_truthy: string_view::of(c"1"),
            expected_falsy: string_view::of(c"2"),
        },
        TestCase {
            code: string_view::of(c"const x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"const x = (a?3:4); r = x"),
            expected_truthy: string_view::of(c"3"),
            expected_falsy: string_view::of(c"4"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; const x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; const x = (r = x)"),
            expected_truthy: string_view::of(c"throws"),
            expected_falsy: string_view::of(c"throws"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; const x = (a?5:6); r = x"),
            expected_truthy: string_view::of(c"5"),
            expected_falsy: string_view::of(c"6"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; let x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; let x = (r = x)"),
            expected_truthy: string_view::of(c"throws"),
            expected_falsy: string_view::of(c"throws"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; let x = (a?7:8); r = x"),
            expected_truthy: string_view::of(c"7"),
            expected_falsy: string_view::of(c"8"),
        },
    ],
});

pub static STORE_TESTS: rt::Const<array<TestCase, 6>> = rt::Const::new(array::<TestCase, 6> {
    __elems: [
        TestCase {
            code: string_view::of(c"var x = 1; x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"var x = (a?(x=4,2):3); r = x"),
            expected_truthy: string_view::of(c"2"),
            expected_falsy: string_view::of(c"3"),
        },
        TestCase {
            code: string_view::of(c"var x = (a?4:5); x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; let x = 1; x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; let x = (a?(x=4,2):3); r = x"),
            expected_truthy: string_view::of(c"throws"),
            expected_falsy: string_view::of(c"3"),
        },
        TestCase {
            code: string_view::of(c"'use strict'; let x = (a?4:5); x = a; r = x"),
            expected_truthy: string_view::of(c"123"),
            expected_falsy: string_view::of(c"0"),
        },
    ],
});

pub unsafe fn run_variable_tests(
    isolate: Ptr<isolate::Isolate>,
    source_format: string_view,
    test_cases: span<TestCase>,
) {
    for i in 0..test_cases.size() {
        let test_case = test_cases.index(i);
        rt::local!(buffer, array<i8, 512>);
        snprintf(span::from_array_mut(buffer), source_format.data(), rt::va!(test_case.code.data()));
        printf(c"#%zu: %s\n".p(), rt::va!(i, buffer.data_mut()));
        rt::local!(tester = FunctionTester::construct(isolate, buffer.data_mut(), 0));
        // Check function with non-falsey parameter.
        if !eq(test_case.expected_truthy, *THROWS.p()) {
            let expected_result = Utils::open_direct_handle_data(
                compile_run(isolate.cast(), test_case.expected_truthy.data()).deref().cast(),
            );
            tester.check_call_with_object_and_object(
                expected_result,
                DirectHandle::from_handle(tester.new_number(123.0)),
                DirectHandle::from_handle_string(tester.new_string(c"result".p())),
            );
        } else {
            tester.check_throws_with_object(
                DirectHandle::from_handle(tester.new_number(123.0)),
                DirectHandle::from_handle_string(tester.new_string(c"result".p())),
            );
        }
        // Check function with falsey parameter.
        if !eq(test_case.expected_falsy, *THROWS.p()) {
            let expected_result = Utils::open_direct_handle_data(
                compile_run(isolate.cast(), test_case.expected_falsy.data()).deref().cast(),
            );
            tester.check_call_with_object_and_object(
                expected_result,
                DirectHandle::from_handle(tester.new_number(0.0)),
                DirectHandle::from_handle_string(tester.new_string(c"result".p())),
            );
        } else {
            tester.check_throws_with_object(
                DirectHandle::from_handle(tester.new_number(0.0)),
                DirectHandle::from_handle_string(tester.new_string(c"result".p())),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackLoadVariablesTest {
    pub base: TestWithContext,
}

rt::derives!(RunVariablesTestStackLoadVariablesTest, base: TestWithContext);

impl RunVariablesTestStackLoadVariablesTest {
    pub unsafe fn test_body(&self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(self),
            *TEST_BODY_SOURCE.p(),
            span::from_array::<11>(LOAD_TESTS.p()),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunVariablesTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackLoadVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 97), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunVariablesTestStackLoadVariablesTest>(TestFactoryImpl::<RunVariablesTestStackLoadVariablesTest>::new_run_variables_test_stack_load_variables_test())).0).release().cast())
    };
}

pub static TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; return r; })"));

impl RunVariablesTestStackLoadVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_VARIABLES_TEST_STACK_LOAD_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackLoadVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestStackLoadVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_STACK_LOAD_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestStackLoadVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunVariablesTestStackLoadVariablesTestVtable {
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
pub struct RunVariablesTestContextLoadVariablesTest {
    pub base: TestWithContext,
}

rt::derives!(RunVariablesTestContextLoadVariablesTest, base: TestWithContext);

impl RunVariablesTestContextLoadVariablesTest {
    pub unsafe fn test_body(&self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(self),
            *RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_BODY_SOURCE.p(),
            span::from_array::<11>(LOAD_TESTS.p()),
        );
    }
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_context_load_variables_test_test_info() {
    *RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunVariablesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextLoadVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 102)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 102), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 102), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunVariablesTestContextLoadVariablesTest>(TestFactoryImpl::<RunVariablesTestContextLoadVariablesTest>::new_run_variables_test_context_load_variables_test())).0).release().cast())
    };
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; function f() {x} return r; })"));

impl RunVariablesTestContextLoadVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextLoadVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestContextLoadVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestContextLoadVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunVariablesTestContextLoadVariablesTestVtable {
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
pub struct RunVariablesTestStackStoreVariablesTest {
    pub base: TestWithContext,
}

rt::derives!(RunVariablesTestStackStoreVariablesTest, base: TestWithContext);

impl RunVariablesTestStackStoreVariablesTest {
    pub unsafe fn test_body(&self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(self),
            *RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_BODY_SOURCE.p(),
            span::from_array::<6>(STORE_TESTS.p()),
        );
    }
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_stack_store_variables_test_test_info() {
    *RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunVariablesTest".p(), rt::zeroed!(allocator<i8>))).0), c"StackStoreVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 108), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunVariablesTestStackStoreVariablesTest>(TestFactoryImpl::<RunVariablesTestStackStoreVariablesTest>::new_run_variables_test_stack_store_variables_test())).0).release().cast())
    };
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; return r; })"));

impl RunVariablesTestStackStoreVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackStoreVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestStackStoreVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestStackStoreVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunVariablesTestStackStoreVariablesTestVtable {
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
pub struct RunVariablesTestContextStoreVariablesTest {
    pub base: TestWithContext,
}

rt::derives!(RunVariablesTestContextStoreVariablesTest, base: TestWithContext);

impl RunVariablesTestContextStoreVariablesTest {
    pub unsafe fn test_body(&self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(self),
            *RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_BODY_SOURCE.p(),
            span::from_array::<6>(STORE_TESTS.p()),
        );
    }
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_context_store_variables_test_test_info() {
    *RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunVariablesTest".p(), rt::zeroed!(allocator<i8>))).0), c"ContextStoreVariables".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 113), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunVariablesTestContextStoreVariablesTest>(TestFactoryImpl::<RunVariablesTestContextStoreVariablesTest>::new_run_variables_test_context_store_variables_test())).0).release().cast())
    };
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; function f() {x} return r; })"));

impl RunVariablesTestContextStoreVariablesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextStoreVariablesTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub delete: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub set_up: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub test_body: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest),
    pub setup: unsafe fn(*mut RunVariablesTestContextStoreVariablesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestContextStoreVariablesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunVariablesTestContextStoreVariablesTestVtable {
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
pub struct RunVariablesTestSelfReferenceVariableTest {
    pub base: TestWithContext,
}

rt::derives!(RunVariablesTestSelfReferenceVariableTest, base: TestWithContext);

impl RunVariablesTestSelfReferenceVariableTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function self() { return self; })".p(),
                0
            )
        );
        t.check_call(DirectHandle::from_handle_js_function(t.function));
        compile_run(TestWithIsolate::isolate(self), c"var self = 'not a function'".p());
        t.check_call(DirectHandle::from_handle_js_function(t.function));
    }
}

pub static RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_self_reference_variable_test_test_info() {
    *RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunVariablesTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelfReferenceVariable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 119), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunVariablesTestSelfReferenceVariableTest>(TestFactoryImpl::<RunVariablesTestSelfReferenceVariableTest>::new_run_variables_test_self_reference_variable_test())).0).release().cast())
    };
}

impl RunVariablesTestSelfReferenceVariableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestSelfReferenceVariableTestVtable {
    pub destroy: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub delete: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub set_up: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub tear_down: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub test_body: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest),
    pub setup: unsafe fn(*mut RunVariablesTestSelfReferenceVariableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RunVariablesTestSelfReferenceVariableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunVariablesTestSelfReferenceVariableTestVtable {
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
