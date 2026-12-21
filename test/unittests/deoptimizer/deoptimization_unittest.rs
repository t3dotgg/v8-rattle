// Copyright 2012 the V8 project authors. All rights reserved.
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
//       notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
//       copyright notice, this list of conditions and the following
//       disclaimer in the documentation and/or other materials provided
//       with the distribution.
//     * Neither the name of Google Inc. nor the names of its
//       contributors may be used to endorse or promote products derived
//       from this software without specific prior written permission.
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
// From test/unittests/deoptimizer/deoptimization-unittest.cc

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest,
    UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest,
    UniquePtrDeoptimizationTestDeoptimizeConstructorMultipleTest, UniquePtrDeoptimizationTestDeoptimizeConstructorTest,
    UniquePtrDeoptimizationTestDeoptimizeMultipleTest, UniquePtrDeoptimizationTestDeoptimizeRecursiveTest,
    UniquePtrDeoptimizationTestDeoptimizeSimpleNestedTest, UniquePtrDeoptimizationTestDeoptimizeSimpleTest,
    UniquePtrDeoptimizationTestDeoptimizeSimpleWithArgumentsTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::strings::snprintf;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_deoptimization_disable_concurrent_recompilation_test, get_type_id_deoptimization_test,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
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
pub struct DeoptimizationTest {
    pub base: TestWithContext,
}

rt::derives!(DeoptimizationTest, base: TestWithContext);

impl DeoptimizationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DEOPTIMIZATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn get_js_function(&self, property_name: Ptr<i8>) -> DirectHandle<JSFunction> {
        let fun = Local::<Function>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, property_name))),
            )
            .to_local_checked(),
        );
        DirectHandle::from_handle(cast::<JSFunction, JSReceiver, _, Handle_2<JSFunction>>(Utils::open_handle_function(
            fun.deref(),
        )))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTest),
    pub delete: unsafe fn(*mut DeoptimizationTest),
    pub set_up: unsafe fn(*mut DeoptimizationTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTest),
    pub test_body: unsafe fn(*mut DeoptimizationTest),
    pub setup: unsafe fn(*mut DeoptimizationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_VTABLE: rt::Const<(rt::VTable<DeoptimizationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeoptimizationTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

// Size of temp buffer for formatting small strings.

/// Utility class to set the following runtime flags when constructed and return
/// to their default state when destroyed:
///   --minimum-invocations-before-optimization --allow-natives-syntax
///   --noturbo-inlining
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowNativesSyntaxNoInlining {
    pub minimum_invocations: i32,
    pub allow_natives_syntax: bool,
    pub turbo_inlining: bool,
}

impl AllowNativesSyntaxNoInlining {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self {
            minimum_invocations: V8_FLAGS.minimum_invocations_before_optimization.to_value(),
            allow_natives_syntax: V8_FLAGS.allow_natives_syntax.to_value(),
            turbo_inlining: V8_FLAGS.turbo_inlining.to_value(),
        };
        V8_FLAGS.minimum_invocations_before_optimization.set(0);
        V8_FLAGS.allow_natives_syntax.set(true);
        V8_FLAGS.turbo_inlining.set(false);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        V8_FLAGS.minimum_invocations_before_optimization.set(self.minimum_invocations);
        V8_FLAGS.allow_natives_syntax.set(self.allow_natives_syntax);
        V8_FLAGS.turbo_inlining.set(self.turbo_inlining);
    }
}

impl rt::Destroy for AllowNativesSyntaxNoInlining {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowNativesSyntaxNoInlining) { AllowNativesSyntaxNoInlining::destroy(&*this) }
}

pub unsafe fn check_js_int32(expected: i32, variable_name: Ptr<i8>, context: Local<Context>) {
    let str_ = Ptr::to(&mut String::new_from_utf8(Isolate::get_current(), variable_name, NewStringType::Normal, -1))
        .to_local_checked();
    check_eq!(
        expected,
        Ptr::to(
            &mut Ptr::to(&mut context.global().get(context, Local::from_local(str_)))
                .to_local_checked()
                .int32_value(context)
        )
        .from_just_move(),
        c"expected == context->Global() ->Get(context, str) .ToLocalChecked() ->Int32Value(context) .FromJust()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeSimpleTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeSimpleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Test lazy deoptimization of a simple function.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;function h() { if (count == 2) %DeoptimizeFunction(f); }function g() { count++; h(); }function f() { g(); };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f();%OptimizeFunctionOnNextCall(f);f();".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Test lazy deoptimization of a simple function. Call the function after the
        // deoptimization while it is still activated further down the stack.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f);               f(false); }function f(x) { if (x) { g(); } else { return } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(true);%OptimizeFunctionOnNextCall(f);f(true);".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeSimple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 109)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 109), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 109), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeSimpleTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeSimpleTest>::new_deoptimization_test_deoptimize_simple_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleTest),
    pub setup: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeSimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeSimpleTestVtable {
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
pub struct DeoptimizationTestDeoptimizeSimpleWithArgumentsTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeSimpleWithArgumentsTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeSimpleWithArgumentsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Test lazy deoptimization of a simple function with some arguments.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;function h(x) { if (count == 2) %DeoptimizeFunction(f); }function g(x, y) { count++; h(x); }function f(x, y, z) { g(1,x); y+z; };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(1, \"2\", false);%OptimizeFunctionOnNextCall(f);f(1, \"2\", false);".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Test lazy deoptimization of a simple function with some arguments. Call the
        // function after the deoptimization while it is still activated further down
        // the stack.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;function g(x, y) { count++;               if (count == 2) %DeoptimizeFunction(f);               f(false, 1, y); }function f(x, y, z) { if (x) { g(x, y); } else { return y + z; } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(true, 1, \"2\");%OptimizeFunctionOnNextCall(f);f(true, 1, \"2\");".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_simple_with_arguments_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeSimpleWithArguments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 155), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeSimpleWithArgumentsTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeSimpleWithArgumentsTest>::new_deoptimization_test_deoptimize_simple_with_arguments_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeSimpleWithArgumentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleWithArgumentsTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleWithArgumentsTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleWithArgumentsTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleWithArgumentsTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleWithArgumentsTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleWithArgumentsTest),
    pub setup:
        unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleWithArgumentsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeSimpleWithArgumentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeSimpleWithArgumentsTestVtable {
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
pub struct DeoptimizationTestDeoptimizeSimpleNestedTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeSimpleNestedTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeSimpleNestedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Test lazy deoptimization of a simple function. Have a nested function call
        // do the deoptimization.
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        TestWithIsolate::run_js(self, c"var count = 0;var result = 0;function h(x, y, z) { return x + y + z; }function g(z) { count++;                if (count == 2) %DeoptimizeFunction(f);                return z;}function f(x,y,z) { return h(x, y, g(z)); };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(1, 2, 3);%OptimizeFunctionOnNextCall(f);result = f(1, 2, 3);".p());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check_js_int32(6, c"result".p(), self.context());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_simple_nested_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeSimpleNested".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 202)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 202), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 202), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeSimpleNestedTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeSimpleNestedTest>::new_deoptimization_test_deoptimize_simple_nested_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeSimpleNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleNestedTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleNestedTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleNestedTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleNestedTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleNestedTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleNestedTest),
    pub setup: unsafe fn(*mut DeoptimizationTestDeoptimizeSimpleNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeSimpleNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeSimpleNestedTestVtable {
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
pub struct DeoptimizationTestDeoptimizeRecursiveTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeRecursiveTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeRecursiveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            // Test lazy deoptimization of a simple function called recursively. Call
            // the function recursively a number of times before deoptimizing it.
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;var calls = 0;function g() { count++; if (count == 2) %DeoptimizeFunction(f); }function f(x) { calls++; if (x > 0) { f(x - 1); } else { g(); } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(10);%OptimizeFunctionOnNextCall(f);f(10);".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check_js_int32(22, c"calls".p(), self.context());
        let fun = Local::<Function>::cast(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"f".p()))),
            )
            .to_local_checked(),
        );
        check!(!fun.base.is_empty(), c"!fun.IsEmpty()");
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_recursive_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeRecursive".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 232)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 232), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 232), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeRecursiveTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeRecursiveTest>::new_deoptimization_test_deoptimize_recursive_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeRecursiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeRecursiveTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeRecursiveTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeRecursiveTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeRecursiveTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeRecursiveTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeRecursiveTest),
    pub setup: unsafe fn(*mut DeoptimizationTestDeoptimizeRecursiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeRecursiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeRecursiveTestVtable {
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
pub struct DeoptimizationTestDeoptimizeMultipleTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeMultipleTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeMultipleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) {                 %DeoptimizeFunction(f1);                 %DeoptimizeFunction(f2);                 %DeoptimizeFunction(f3);                 %DeoptimizeFunction(f4);}               }function f4(x) { g(); };function f3(x, y, z) { f4(); return x + y + z; };function f2(x, y) { return x + f3(y + 1, y + 1, y + 1) + y; };function f1(x) { return f2(x + 1, x + 1) + x; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f4);%PrepareFunctionForOptimization(f3);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(f1);f1(1);%OptimizeFunctionOnNextCall(f1);result = f1(1);".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check_js_int32(14, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_multiple_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeMultiple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 261)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 261), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 261), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeMultipleTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeMultipleTest>::new_deoptimization_test_deoptimize_multiple_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeMultipleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeMultipleTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeMultipleTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeMultipleTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeMultipleTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeMultipleTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeMultipleTest),
    pub setup: unsafe fn(*mut DeoptimizationTestDeoptimizeMultipleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeMultipleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeMultipleTestVtable {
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
pub struct DeoptimizationTestDeoptimizeConstructorTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeConstructorTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeConstructorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f); }function f() {  g(); };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);new f() instanceof f;%OptimizeFunctionOnNextCall(f);result = new f() instanceof f;".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p())))
            )
            .to_local_checked()
            .is_true(),
            c"context() ->Global() ->Get(context(), NewString(\"result\")) .ToLocalChecked() ->IsTrue()"
        );
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f); }function f(x, y) { this.x = x; g(); this.y = y; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);new f(1, 2);%OptimizeFunctionOnNextCall(f);result = new f(1, 2);result = result.x + result.y;".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check_js_int32(3, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_constructor_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeConstructor".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 296)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 296), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 296), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeConstructorTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeConstructorTest>::new_deoptimization_test_deoptimize_constructor_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeConstructorTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorTest),
    pub setup: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeConstructorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeConstructorTestVtable {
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
pub struct DeoptimizationTestDeoptimizeConstructorMultipleTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationTestDeoptimizeConstructorMultipleTest, base: DeoptimizationTest);

impl DeoptimizationTestDeoptimizeConstructorMultipleTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            TestWithIsolate::run_js(self, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) {                 %DeoptimizeFunction(f1);                 %DeoptimizeFunction(f2);                 %DeoptimizeFunction(f3);                 %DeoptimizeFunction(f4);}               }function f4(x) { this.result = x; g(); };function f3(x, y, z) { this.result = new f4(x + y + z).result; };function f2(x, y) {    this.result = x + new f3(y + 1, y + 1, y + 1).result + y; };function f1(x) { this.result = new f2(x + 1, x + 1).result + x; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f4);%PrepareFunctionForOptimization(f3);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(f1);new f1(1).result;%OptimizeFunctionOnNextCall(f1);result = new f1(1).result;".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check_js_int32(2, c"count".p(), self.context());
        check_js_int32(14, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_constructor_multiple_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeConstructorMultiple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 343)).0), get_type_id_deoptimization_test(), SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 343), SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 343), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationTestDeoptimizeConstructorMultipleTest>(TestFactoryImpl::<DeoptimizationTestDeoptimizeConstructorMultipleTest>::new_deoptimization_test_deoptimize_constructor_multiple_test())).0).release().cast())
    };
}

impl DeoptimizationTestDeoptimizeConstructorMultipleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeConstructorMultipleTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorMultipleTest),
    pub delete: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorMultipleTest),
    pub set_up: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorMultipleTest),
    pub tear_down: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorMultipleTest),
    pub test_body: unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorMultipleTest),
    pub setup:
        unsafe fn(*mut DeoptimizationTestDeoptimizeConstructorMultipleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationTestDeoptimizeConstructorMultipleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationTestDeoptimizeConstructorMultipleTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTest {
    pub base: DeoptimizationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTest, base: DeoptimizationTest);

impl DeoptimizationDisableConcurrentRecompilationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationTest::destroy(self); }

    #[inline]
    pub unsafe fn compile_constructor_with_deoptimizing_value_of(&self) {
        TestWithIsolate::run_js(self, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.valueOf = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 8};".p());
    }

    #[inline]
    pub unsafe fn set_up_test_suite() { V8_FLAGS.concurrent_recompilation.set(false); }

    #[inline]
    pub unsafe fn test_deoptimize_binary_op(&self, binary_op: Ptr<i8>) {
        rt::local!(f_source_buffer, array<i8, 80>);
        snprintf(
            span::from_array_mut(f_source_buffer),
            c"function f(x, y) { return x %s y; };".p(),
            rt::va!(binary_op),
        );
        let f_source = f_source_buffer.data_mut();
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        // Compile function f and collect to type feedback to insert binary op stub
        // call in the optimized code.
        V8_FLAGS.minimum_invocations_before_optimization.set(0);
        self.compile_constructor_with_deoptimizing_value_of();
        TestWithIsolate::run_js(self, f_source);
        TestWithIsolate::run_js(self, c"%PrepareFunctionForOptimization(X);%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f(8, new X());};".p());
        // Compile an optimized version of f.
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f);f(7, new X());".p());
        check!(
            !TestWithIsolate::i_isolate(self).use_optimizer()
                || self
                    .get_js_function(c"f".p())
                    .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Call f and force deoptimization while processing the binary operation.
        TestWithIsolate::run_js(self, c"deopt = true;var result = f(7, new X());".p());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest),
    pub setup: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let f_source = c"function f(x, y) { return x + y; };".p();
        // Compile function f and collect to type feedback to insert binary op
        // stub call in the optimized code.
        TestWithIsolate::run_js(self, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.toString = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 'an X'};".p());
        TestWithIsolate::run_js(self, f_source);
        TestWithIsolate::run_js(
            self,
            c"%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f('a+', new X());};".p(),
        );
        // Compile an optimized version of f.
        TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f);f('a+', new X());".p());
        check!(
            !TestWithIsolate::i_isolate(self).use_optimizer()
                || self
                    .get_js_function(c"f".p())
                    .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Call f and force deoptimization while processing the binary operation.
        TestWithIsolate::run_js(self, c"deopt = true;var result = f('a+', new X());".p());
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(1, c"count".p(), self.context());
        let result = Ptr::to(
            &mut self
                .context()
                .global()
                .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p()))),
        )
        .to_local_checked();
        check!(result.is_string(), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(TestWithIsolate::isolate(self), result));
        check_eq!(0, strcmp(c"a+an X".as_ptr(), (*utf8).deref_mut().raw()), c"0 == strcmp(\"a+an X\", *utf8)");
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_string_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeBinaryOperationADDString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 430)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 430), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 430), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_string_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest),
    pub tear_down:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest),
    pub test_body:
        unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_VTABLE:
    rt::Const<(
        rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTestVtable>,
    )> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        self.test_deoptimize_binary_op(c"+".p());
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(15, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeBinaryOperationADD".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 480)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 480), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 480), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_VTABLE: rt::Const<
    (rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        self.test_deoptimize_binary_op(c"-".p());
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(-1, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_sub_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeBinaryOperationSUB".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 491)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 491), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 491), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_sub_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_VTABLE: rt::Const<
    (rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        self.test_deoptimize_binary_op(c"*".p());
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(56, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mul_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeBinaryOperationMUL".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 502)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 502), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 502), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mul_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_VTABLE: rt::Const<
    (rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        self.test_deoptimize_binary_op(c"/".p());
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(0, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_div_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeBinaryOperationDIV".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 514)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 514), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 514), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_div_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_VTABLE: rt::Const<
    (rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        self.test_deoptimize_binary_op(c"%".p());
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(7, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mod_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeBinaryOperationMOD".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 525)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 525), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 525), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mod_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_VTABLE: rt::Const<
    (rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        let f_source = c"function f(x, y) { return x < y; };".p();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile function f and collect to type feedback to insert compare ic
            // call in the optimized code.
            TestWithIsolate::run_js(self, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.toString = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 'b'};".p());
            TestWithIsolate::run_js(self, f_source);
            TestWithIsolate::run_js(
                self,
                c"%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f('a', new X());};".p(),
            );
            // Compile an optimized version of f.
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f);f('a', new X());".p());
            check!(
                !TestWithIsolate::i_isolate(self).use_optimizer()
                    || self
                        .get_js_function(c"f".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
            );
            // Call f and force deoptimization while processing the comparison.
            TestWithIsolate::run_js(self, c"deopt = true;var result = f('a', new X());".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check!(
            !self
                .get_js_function(c"f".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(1, c"result".p(), self.context());
        check!(
            Ptr::to(
                &mut self
                    .context()
                    .global()
                    .get(self.context(), Local::from_local(TestWithIsolate::new_string(self, c"result".p())))
            )
            .to_local_checked()
            .is_true(),
            c"context() ->Global() ->Get(context(), NewString(\"result\")) .ToLocalChecked() ->IsTrue()"
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_compare_test_test_info() {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeCompare".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 535)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 535), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 535), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_compare_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Functions to generate load/store/keyed load/keyed store IC calls.
        let f1_source = c"function f1(x) { return x.y; };".p();
        let g1_source = c"function g1(x) { x.y = 1; };".p();
        let f2_source = c"function f2(x, y) { return x[y]; };".p();
        let g2_source = c"function g2(x, y) { x[y] = 1; };".p();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile functions and collect to type feedback to insert ic
            // calls in the optimized code.
            TestWithIsolate::run_js(self, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.__defineGetter__('y', function () {  if (deopt) { count++; %DeoptimizeFunction(f1); };  return 13;});X.prototype.__defineSetter__('y', function () {  if (deopt) { count++; %DeoptimizeFunction(g1); };});X.prototype.__defineGetter__('z', function () {  if (deopt) { count++; %DeoptimizeFunction(f2); };  return 13;});X.prototype.__defineSetter__('z', function () {  if (deopt) { count++; %DeoptimizeFunction(g2); };});".p());
            TestWithIsolate::run_js(self, f1_source);
            TestWithIsolate::run_js(self, g1_source);
            TestWithIsolate::run_js(self, f2_source);
            TestWithIsolate::run_js(self, g2_source);
            TestWithIsolate::run_js(self, c"%PrepareFunctionForOptimization(f1);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(g1);%PrepareFunctionForOptimization(g2);for (var i = 0; i < 5; i++) {  f1(new X());  g1(new X());  f2(new X(), 'z');  g2(new X(), 'z');};".p());
            // Compile an optimized version of the functions.
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f1);f1(new X());".p());
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(g1);g1(new X());".p());
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f2);f2(new X(), 'z');".p());
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(g2);g2(new X(), 'z');".p());
            if TestWithIsolate::i_isolate(self).use_optimizer() {
                check!(
                    self.get_js_function(c"f1".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    self.get_js_function(c"g1".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    self.get_js_function(c"f2".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    self.get_js_function(c"g2".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
                );
            }
            // Call functions and force deoptimization while processing the ics.
            TestWithIsolate::run_js(
                self,
                c"deopt = true;var result = f1(new X());g1(new X());f2(new X(), 'z');g2(new X(), 'z');".p(),
            );
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check!(
            !self
                .get_js_function(c"f1".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !self
                .get_js_function(c"g1".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !self
                .get_js_function(c"f2".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !self
                .get_js_function(c"g2".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(4, c"count".p(), self.context());
        check_js_int32(13, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_test_test_info() {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeLoadICStoreIC".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 585)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 585), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 585), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_VTABLE: rt::Const<(
    rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTestVtable {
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
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

rt::derives!(DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest, base: DeoptimizationDisableConcurrentRecompilationTest);

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest {
    pub unsafe fn test_body(&self) {
        rt::object!(manual_gc_scope = ManualGCScope::construct(TestWithIsolate::i_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(TestWithIsolate::isolate(self)));
        // Functions to generate load/store/keyed load/keyed store IC calls.
        let f1_source = c"function f1(x) { return x.y; };".p();
        let g1_source = c"function g1(x) { x.y = 1; };".p();
        let f2_source = c"function f2(x, y) { return x[y]; };".p();
        let g2_source = c"function g2(x, y) { x[y] = 1; };".p();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile functions and collect to type feedback to insert ic
            // calls in the optimized code.
            TestWithIsolate::run_js(self, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.__defineGetter__('y', function () {  g1(this);  return 13;});X.prototype.__defineSetter__('y', function () {  f2(this, 'z');});X.prototype.__defineGetter__('z', function () {  g2(this, 'z');});X.prototype.__defineSetter__('z', function () {  if (deopt) {    count++;    %DeoptimizeFunction(f1);    %DeoptimizeFunction(g1);    %DeoptimizeFunction(f2);    %DeoptimizeFunction(g2); };});".p());
            TestWithIsolate::run_js(self, f1_source);
            TestWithIsolate::run_js(self, g1_source);
            TestWithIsolate::run_js(self, f2_source);
            TestWithIsolate::run_js(self, g2_source);
            TestWithIsolate::run_js(self, c"%PrepareFunctionForOptimization(f1);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(g1);%PrepareFunctionForOptimization(g2);for (var i = 0; i < 5; i++) {  f1(new X());  g1(new X());  f2(new X(), 'z');  g2(new X(), 'z');};".p());
            // Compile an optimized version of the functions.
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f1);f1(new X());".p());
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(g1);g1(new X());".p());
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(f2);f2(new X(), 'z');".p());
            TestWithIsolate::run_js(self, c"%OptimizeFunctionOnNextCall(g2);g2(new X(), 'z');".p());
            if TestWithIsolate::i_isolate(self).use_optimizer() {
                check!(
                    self.get_js_function(c"f1".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    self.get_js_function(c"g1".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    self.get_js_function(c"f2".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    self.get_js_function(c"g2".p())
                        .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
                    c"GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
                );
            }
            // Call functions and force deoptimization while processing the ics.
            TestWithIsolate::run_js(self, c"deopt = true;var result = f1(new X());".p());
        }
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
        check!(
            !self
                .get_js_function(c"f1".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !self
                .get_js_function(c"g1".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !self
                .get_js_function(c"f2".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !self
                .get_js_function(c"g2".p())
                .has_attached_optimized_code(IsolateForSandbox::from_isolate(TestWithIsolate::i_isolate(self))),
            c"!GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(1, c"count".p(), self.context());
        check_js_int32(13, c"result".p(), self.context());
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_nested_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DeoptimizationDisableConcurrentRecompilationTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptimizeLoadICStoreICNested".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 673)).0), get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 673), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".p(), 673), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest>(TestFactoryImpl::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_nested_test())).0).release().cast())
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DeoptimizationDisableConcurrentRecompilationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTestVtable {
    pub destroy: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest),
    pub delete: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest),
    pub set_up: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest),
    pub tear_down: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest),
    pub test_body: unsafe fn(*mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest),
    pub setup: unsafe fn(
        *mut DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_VTABLE:
    rt::Const<(rt::VTable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTestVtable {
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
