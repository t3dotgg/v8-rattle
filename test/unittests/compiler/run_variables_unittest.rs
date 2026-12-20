// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-variables-unittest.cc

use crate::include::v8_data::Data;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_message::ScriptOrigin;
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
use crate::src::base::strings::sn_print_f;
use crate::src::execution::isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects::Object;
use crate::src::utils::utils::print_f;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_context;
use crate::test_::unittests::test_utils::{TestWithContext, TestWithIsolate};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub unsafe fn compile_run(isolate: *mut Isolate, source: *const i8) -> Local<Value> {
    let context = Isolate::get_current_context(isolate);
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, source, NewStringType::Normal, -1)),
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    MaybeLocal::<Value>::to_local_checked(&mut Script::run(Local::<Script>::arrow(&raw const script), context))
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
    isolate: *mut isolate::Isolate,
    source_format: string_view,
    test_cases: span<TestCase, *const TestCase>,
) {
    for i in 0..test_cases.size() {
        let test_case = test_cases.index(i);
        rt::local!(buffer, array<i8, 512>);
        sn_print_f(
            <span<i8>>::from_array_mut::<array<i8, 512>, 512>(buffer),
            source_format.data(),
            rt::va!((*test_case).code.data()),
        );
        print_f(c"#%zu: %s\n".as_ptr(), rt::va!(i, array::<i8, 512>::data_mut(buffer)));
        rt::local!(tester = FunctionTester::construct(isolate, array::<i8, 512>::data_mut(buffer), 0));
        // Check function with non-falsey parameter.
        if !eq((*test_case).expected_truthy, *THROWS.p()) {
            let expected_result = Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(
                isolate as *mut Isolate,
                (*test_case).expected_truthy.data(),
            )) as *const Data);
            FunctionTester::check_call_with_a_and_b(
                tester,
                expected_result,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 123.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        } else {
            FunctionTester::check_throws_with_b(
                tester,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 123.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        }
        // Check function with falsey parameter.
        if !eq((*test_case).expected_falsy, *THROWS.p()) {
            let expected_result = Utils::open_direct_handle_data(Local::<Value>::deref(&compile_run(
                isolate as *mut Isolate,
                (*test_case).expected_falsy.data(),
            )) as *const Data);
            FunctionTester::check_call_with_a_and_b(
                tester,
                expected_result,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 0.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        } else {
            FunctionTester::check_throws_with_b(
                tester,
                DirectHandle::<Object>::from_handle(FunctionTester::new_number(tester, 0.0)),
                DirectHandle::<Object>::from_handle_string(FunctionTester::new_string(tester, c"result".as_ptr())),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackLoadVariablesTest {
    pub base: TestWithContext,
}

impl RunVariablesTestStackLoadVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            *TEST_BODY_SOURCE.p(),
            span::<TestCase, *const TestCase>::from_array::<11>(LOAD_TESTS.p()),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StackLoadVariables".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 97)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 97), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 97), UniquePtrRunVariablesTestStackLoadVariablesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunVariablesTestStackLoadVariablesTest>, UniquePtrRunVariablesTestStackLoadVariablesTest>(TestFactoryImpl::<RunVariablesTestStackLoadVariablesTest>::new_run_variables_test_stack_load_variables_test())).0) as *mut TestFactoryBase)
    };
}

pub static TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; return r; })"));

impl RunVariablesTestStackLoadVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_VARIABLES_TEST_STACK_LOAD_VARIABLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunVariablesTestStackLoadVariablesTestVtable {
        destroy: RunVariablesTestStackLoadVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestStackLoadVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestStackLoadVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextLoadVariablesTest {
    pub base: TestWithContext,
}

impl RunVariablesTestContextLoadVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            *RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_BODY_SOURCE.p(),
            span::<TestCase, *const TestCase>::from_array::<11>(LOAD_TESTS.p()),
        );
    }
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_context_load_variables_test_test_info() {
    *RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ContextLoadVariables".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 102)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 102), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 102), UniquePtrRunVariablesTestContextLoadVariablesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunVariablesTestContextLoadVariablesTest>, UniquePtrRunVariablesTestContextLoadVariablesTest>(TestFactoryImpl::<RunVariablesTestContextLoadVariablesTest>::new_run_variables_test_context_load_variables_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; function f() {x} return r; })"));

impl RunVariablesTestContextLoadVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_VARIABLES_TEST_CONTEXT_LOAD_VARIABLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunVariablesTestContextLoadVariablesTestVtable {
        destroy: RunVariablesTestContextLoadVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestContextLoadVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestContextLoadVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestStackStoreVariablesTest {
    pub base: TestWithContext,
}

impl RunVariablesTestStackStoreVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            *RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_BODY_SOURCE.p(),
            span::<TestCase, *const TestCase>::from_array::<6>(STORE_TESTS.p()),
        );
    }
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_stack_store_variables_test_test_info() {
    *RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"StackStoreVariables".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 108)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 108), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 108), UniquePtrRunVariablesTestStackStoreVariablesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunVariablesTestStackStoreVariablesTest>, UniquePtrRunVariablesTestStackStoreVariablesTest>(TestFactoryImpl::<RunVariablesTestStackStoreVariablesTest>::new_run_variables_test_stack_store_variables_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; return r; })"));

impl RunVariablesTestStackStoreVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_VARIABLES_TEST_STACK_STORE_VARIABLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunVariablesTestStackStoreVariablesTestVtable {
        destroy: RunVariablesTestStackStoreVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestStackStoreVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestStackStoreVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestContextStoreVariablesTest {
    pub base: TestWithContext,
}

impl RunVariablesTestContextStoreVariablesTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_variable_tests(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            *RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_BODY_SOURCE.p(),
            span::<TestCase, *const TestCase>::from_array::<6>(STORE_TESTS.p()),
        );
    }
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_context_store_variables_test_test_info() {
    *RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ContextStoreVariables".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 113)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 113), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 113), UniquePtrRunVariablesTestContextStoreVariablesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunVariablesTestContextStoreVariablesTest>, UniquePtrRunVariablesTestContextStoreVariablesTest>(TestFactoryImpl::<RunVariablesTestContextStoreVariablesTest>::new_run_variables_test_context_store_variables_test())).0) as *mut TestFactoryBase)
    };
}

pub static RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_TEST_BODY_SOURCE: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"(function(a,r) { %s; function f() {x} return r; })"));

impl RunVariablesTestContextStoreVariablesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_VARIABLES_TEST_CONTEXT_STORE_VARIABLES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunVariablesTestContextStoreVariablesTestVtable {
        destroy: RunVariablesTestContextStoreVariablesTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestContextStoreVariablesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestContextStoreVariablesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunVariablesTestSelfReferenceVariableTest {
    pub base: TestWithContext,
}

impl RunVariablesTestSelfReferenceVariableTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                c"(function self() { return self; })".as_ptr(),
                0
            )
        );
        FunctionTester::check_call(t, DirectHandle::<Object>::from_handle_js_function((*t).function));
        compile_run(TestWithIsolate::isolate(this as *const TestWithIsolate), c"var self = 'not a function'".as_ptr());
        FunctionTester::check_call(t, DirectHandle::<Object>::from_handle_js_function((*t).function));
    }
}

pub static RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_variables_test_self_reference_variable_test_test_info() {
    *RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"RunVariablesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SelfReferenceVariable".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 119)).0, get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 119), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-variables-unittest.cc".as_ptr(), 119), UniquePtrRunVariablesTestSelfReferenceVariableTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<RunVariablesTestSelfReferenceVariableTest>, UniquePtrRunVariablesTestSelfReferenceVariableTest>(TestFactoryImpl::<RunVariablesTestSelfReferenceVariableTest>::new_run_variables_test_self_reference_variable_test())).0) as *mut TestFactoryBase)
    };
}

impl RunVariablesTestSelfReferenceVariableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
        *(this as *mut *const rt::Table) = rt::table!(RUN_VARIABLES_TEST_SELF_REFERENCE_VARIABLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(this as *mut TestWithContext);
    }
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
    type_info: std::ptr::null(),
    slots: RunVariablesTestSelfReferenceVariableTestVtable {
        destroy: RunVariablesTestSelfReferenceVariableTest::destroy,
        delete: |p0| unsafe {
            RunVariablesTestSelfReferenceVariableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunVariablesTestSelfReferenceVariableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
