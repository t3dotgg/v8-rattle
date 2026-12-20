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

use crate::imports::strcmp;
use crate::include::v8_context::Context;
use crate::include::v8_function::Function;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::{NewStringType, String, Utf8Value};
use crate::include::v8_value::Value;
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
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::strings::sn_print_f;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::casting::cast;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_deoptimization_disable_concurrent_recompilation_test, get_type_id_deoptimization_test,
};
use crate::test_::unittests::heap::heap_utils::ManualGCScope;
use crate::test_::unittests::test_utils::{
    WithContextMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl DeoptimizationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const DEOPTIMIZATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }

    #[inline]
    pub unsafe fn get_js_function(this: *mut Self, property_name: *const i8) -> DirectHandle<JSFunction> {
        let fun = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                property_name,
            )),
        )));
        DirectHandle::from_handle(cast::<Handle<JSReceiver>, Handle<JSFunction>, JSFunction, JSReceiver>(
            Utils::open_handle_function(Local::<Function>::deref(&raw const fun)),
        ))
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
        type_info: std::ptr::null(),
        slots: DeoptimizationTestVtable {
            destroy: DeoptimizationTest::destroy,
            delete: |p0| unsafe {
                DeoptimizationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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
            minimum_invocations: (*V8_FLAGS.p()).minimum_invocations_before_optimization.to_i32(),
            allow_natives_syntax: (*V8_FLAGS.p()).allow_natives_syntax.to_bool(),
            turbo_inlining: (*V8_FLAGS.p()).turbo_inlining.to_bool(),
        };
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).minimum_invocations_before_optimization, 0);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, false);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<i32>::set(
            &raw mut (*V8_FLAGS.p()).minimum_invocations_before_optimization,
            (*this).minimum_invocations,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, (*this).allow_natives_syntax);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).turbo_inlining, (*this).turbo_inlining);
    }
}

impl rt::Destroy for AllowNativesSyntaxNoInlining {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowNativesSyntaxNoInlining) { AllowNativesSyntaxNoInlining::destroy(this) }
}

pub unsafe fn check_js_int32(expected: i32, variable_name: *const i8, context: Local<Context>) {
    let str_ = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        Isolate::get_current(),
        variable_name,
        NewStringType::Normal,
        -1,
    ));
    check_eq!(
        expected,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(
            Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(str_)
            ))),
            context
        )),
        c"expected == context->Global() ->Get(context, str) .ToLocalChecked() ->Int32Value(context) .FromJust()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Test lazy deoptimization of a simple function.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;function h() { if (count == 2) %DeoptimizeFunction(f); }function g() { count++; h(); }function f() { g(); };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f();%OptimizeFunctionOnNextCall(f);f();".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Test lazy deoptimization of a simple function. Call the function after the
        // deoptimization while it is still activated further down the stack.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f);               f(false); }function f(x) { if (x) { g(); } else { return } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(true);%OptimizeFunctionOnNextCall(f);f(true);".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrDeoptimizationTestDeoptimizeSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeSimpleTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeSimpleTest>::new_deoptimization_test_deoptimize_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeSimpleTestVtable {
        destroy: DeoptimizationTestDeoptimizeSimpleTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeSimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeSimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleWithArgumentsTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeSimpleWithArgumentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Test lazy deoptimization of a simple function with some arguments.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;function h(x) { if (count == 2) %DeoptimizeFunction(f); }function g(x, y) { count++; h(x); }function f(x, y, z) { g(1,x); y+z; };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(1, \"2\", false);%OptimizeFunctionOnNextCall(f);f(1, \"2\", false);".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Test lazy deoptimization of a simple function with some arguments. Call the
        // function after the deoptimization while it is still activated further down
        // the stack.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;function g(x, y) { count++;               if (count == 2) %DeoptimizeFunction(f);               f(false, 1, y); }function f(x, y, z) { if (x) { g(x, y); } else { return y + z; } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(true, 1, \"2\");%OptimizeFunctionOnNextCall(f);f(true, 1, \"2\");".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_simple_with_arguments_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeSimpleWithArgumentsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeSimpleWithArguments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrDeoptimizationTestDeoptimizeSimpleWithArgumentsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeSimpleWithArgumentsTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeSimpleWithArgumentsTest>::new_deoptimization_test_deoptimize_simple_with_arguments_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeSimpleWithArgumentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_WITH_ARGUMENTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeSimpleWithArgumentsTestVtable {
        destroy: DeoptimizationTestDeoptimizeSimpleWithArgumentsTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeSimpleWithArgumentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeSimpleWithArgumentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeSimpleNestedTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeSimpleNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Test lazy deoptimization of a simple function. Have a nested function call
        // do the deoptimization.
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;function h(x, y, z) { return x + y + z; }function g(z) { count++;                if (count == 2) %DeoptimizeFunction(f);                return z;}function f(x,y,z) { return h(x, y, g(z)); };%PrepareFunctionForOptimization(h);%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(1, 2, 3);%OptimizeFunctionOnNextCall(f);result = f(1, 2, 3);".as_ptr());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
            check_js_int32(
                2,
                c"count".as_ptr(),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            );
            check_js_int32(
                6,
                c"result".as_ptr(),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            );
            check!(
                !JSFunction::has_attached_optimized_code(
                    DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                        .arrow()
                        .arrow()
                        .arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                ),
                c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
            );
        }
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_simple_nested_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeSimpleNestedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeSimpleNested".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                202,
            ),
            UniquePtrDeoptimizationTestDeoptimizeSimpleNestedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeSimpleNestedTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeSimpleNestedTest>::new_deoptimization_test_deoptimize_simple_nested_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeSimpleNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_SIMPLE_NESTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeSimpleNestedTestVtable {
        destroy: DeoptimizationTestDeoptimizeSimpleNestedTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeSimpleNestedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeSimpleNestedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeRecursiveTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeRecursiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            // Test lazy deoptimization of a simple function called recursively. Call
            // the function recursively a number of times before deoptimizing it.
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var calls = 0;function g() { count++; if (count == 2) %DeoptimizeFunction(f); }function f(x) { calls++; if (x > 0) { f(x - 1); } else { g(); } };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);f(10);%OptimizeFunctionOnNextCall(f);f(10);".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            22,
            c"calls".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let fun = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"f".as_ptr(),
            )),
        )));
        check!(!fun.base.base.is_empty(), c"!fun.IsEmpty()");
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_recursive_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeRecursiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeRecursive".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    232,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                232,
            ),
            UniquePtrDeoptimizationTestDeoptimizeRecursiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeRecursiveTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeRecursiveTest>::new_deoptimization_test_deoptimize_recursive_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeRecursiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_RECURSIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeRecursiveTestVtable {
        destroy: DeoptimizationTestDeoptimizeRecursiveTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeRecursiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeRecursiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeMultipleTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeMultipleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) {                 %DeoptimizeFunction(f1);                 %DeoptimizeFunction(f2);                 %DeoptimizeFunction(f3);                 %DeoptimizeFunction(f4);}               }function f4(x) { g(); };function f3(x, y, z) { f4(); return x + y + z; };function f2(x, y) { return x + f3(y + 1, y + 1, y + 1) + y; };function f1(x) { return f2(x + 1, x + 1) + x; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f4);%PrepareFunctionForOptimization(f3);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(f1);f1(1);%OptimizeFunctionOnNextCall(f1);result = f1(1);".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            14,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_multiple_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeMultipleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeMultiple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    261,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                261,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                261,
            ),
            UniquePtrDeoptimizationTestDeoptimizeMultipleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeMultipleTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeMultipleTest>::new_deoptimization_test_deoptimize_multiple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeMultipleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_MULTIPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeMultipleTestVtable {
        destroy: DeoptimizationTestDeoptimizeMultipleTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeMultipleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeMultipleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeConstructorTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f); }function f() {  g(); };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);new f() instanceof f;%OptimizeFunctionOnNextCall(f);result = new f() instanceof f;".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(
            Value::is_true(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"result".as_ptr()
                ))
            )))),
            c"context() ->Global() ->Get(context(), NewString(\"result\")) .ToLocalChecked() ->IsTrue()"
        );
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) %DeoptimizeFunction(f); }function f(x, y) { this.x = x; g(); this.y = y; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f);new f(1, 2);%OptimizeFunctionOnNextCall(f);result = new f(1, 2);result = result.x + result.y;".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            3,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_constructor_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    296,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                296,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                296,
            ),
            UniquePtrDeoptimizationTestDeoptimizeConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeConstructorTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeConstructorTest>::new_deoptimization_test_deoptimize_constructor_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeConstructorTestVtable {
        destroy: DeoptimizationTestDeoptimizeConstructorTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationTestDeoptimizeConstructorMultipleTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationTestDeoptimizeConstructorMultipleTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;function g() { count++;               if (count == 2) {                 %DeoptimizeFunction(f1);                 %DeoptimizeFunction(f2);                 %DeoptimizeFunction(f3);                 %DeoptimizeFunction(f4);}               }function f4(x) { this.result = x; g(); };function f3(x, y, z) { this.result = new f4(x + y + z).result; };function f2(x, y) {    this.result = x + new f3(y + 1, y + 1, y + 1).result + y; };function f1(x) { this.result = new f2(x + 1, x + 1).result + x; };%PrepareFunctionForOptimization(g);%PrepareFunctionForOptimization(f4);%PrepareFunctionForOptimization(f3);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(f1);new f1(1).result;%OptimizeFunctionOnNextCall(f1);result = new f1(1).result;".as_ptr());
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check_js_int32(
            2,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            14,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_deoptimization_test_deoptimize_constructor_multiple_test_test_info() {
    *DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationTestDeoptimizeConstructorMultipleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DeoptimizationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptimizeConstructorMultiple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    343,
                );
                t_2.live()
            },
            get_type_id_deoptimization_test(),
            SuiteApiResolver::<DeoptimizationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                343,
            ),
            SuiteApiResolver::<DeoptimizationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(),
                343,
            ),
            UniquePtrDeoptimizationTestDeoptimizeConstructorMultipleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationTestDeoptimizeConstructorMultipleTest>>(TestFactoryImplVtable::<DeoptimizationTestDeoptimizeConstructorMultipleTest>::new_deoptimization_test_deoptimize_constructor_multiple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DeoptimizationTestDeoptimizeConstructorMultipleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_TEST_DEOPTIMIZE_CONSTRUCTOR_MULTIPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationTestDeoptimizeConstructorMultipleTestVtable {
        destroy: DeoptimizationTestDeoptimizeConstructorMultipleTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationTestDeoptimizeConstructorMultipleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationTestDeoptimizeConstructorMultipleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTest {
    pub base: DeoptimizationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationTest::construct(this as *mut DeoptimizationTest);
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DeoptimizationTest::destroy(this as *mut DeoptimizationTest); }

    #[inline]
    pub unsafe fn compile_constructor_with_deoptimizing_value_of(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.valueOf = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 8};".as_ptr());
    }

    #[inline]
    pub unsafe fn set_up_test_suite() {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_recompilation, false);
    }

    #[inline]
    pub unsafe fn test_deoptimize_binary_op(this: *mut Self, binary_op: *const i8) {
        rt::local!(f_source_buffer, array<i8, 80>);
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 80>, 80>(f_source_buffer),
            c"function f(x, y) { return x %s y; };".as_ptr(),
            rt::va!(binary_op),
        );
        let f_source = array::<i8, 80>::data(f_source_buffer);
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        // Compile function f and collect to type feedback to insert binary op stub
        // call in the optimized code.
        FlagValue::<i32>::set(&raw mut (*V8_FLAGS.p()).minimum_invocations_before_optimization, 0);
        Self::compile_constructor_with_deoptimizing_value_of(this);
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            f_source,
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"%PrepareFunctionForOptimization(X);%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f(8, new X());};".as_ptr());
        // Compile an optimized version of f.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"%OptimizeFunctionOnNextCall(f);f(7, new X());".as_ptr(),
        );
        check!(
            !isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )) || JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Call f and force deoptimization while processing the binary operation.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"deopt = true;var result = f(7, new X());".as_ptr(),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let f_source: *const i8 = c"function f(x, y) { return x + y; };".as_ptr();
        // Compile function f and collect to type feedback to insert binary op
        // stub call in the optimized code.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.toString = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 'an X'};".as_ptr());
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            f_source,
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f('a+', new X());};".as_ptr(),
        );
        // Compile an optimized version of f.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"%OptimizeFunctionOnNextCall(f);f('a+', new X());".as_ptr(),
        );
        check!(
            !isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )) || JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        // Call f and force deoptimization while processing the binary operation.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"deopt = true;var result = f('a+', new X());".as_ptr(),
        );
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let result = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            )))),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"result".as_ptr(),
            )),
        ));
        check!(Value::is_string(Local::<Value>::arrow(&raw const result)), c"result->IsString()");
        rt::object!(utf8 = Utf8Value::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), result));
        check_eq!(0, strcmp(c"a+an X".as_ptr(), Utf8Value::deref(utf8)), c"0 == strcmp(\"a+an X\", *utf8)");
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_string_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_TEST_INFO
        .start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeBinaryOperationADDString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 430);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 430), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 430), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_string_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) = &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        DeoptimizationDisableConcurrentRecompilationTest::test_deoptimize_binary_op(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"+".as_ptr(),
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            15,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeBinaryOperationADD".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 480);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 480), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 480), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_add_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_ADD_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationADDTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        DeoptimizationDisableConcurrentRecompilationTest::test_deoptimize_binary_op(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"-".as_ptr(),
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            -1,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_sub_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeBinaryOperationSUB".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 491);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 491), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 491), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_sub_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_SUB_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationSUBTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        DeoptimizationDisableConcurrentRecompilationTest::test_deoptimize_binary_op(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"*".as_ptr(),
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            56,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mul_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeBinaryOperationMUL".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 502);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 502), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 502), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mul_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MUL_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMULTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        DeoptimizationDisableConcurrentRecompilationTest::test_deoptimize_binary_op(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"/".as_ptr(),
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            0,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_div_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeBinaryOperationDIV".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 514);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 514), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 514), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_div_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_DIV_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationDIVTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        DeoptimizationDisableConcurrentRecompilationTest::test_deoptimize_binary_op(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
            c"%".as_ptr(),
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            7,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mod_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeBinaryOperationMOD".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 525);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 525), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 525), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_binary_operation_mod_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_BINARY_OPERATION_MOD_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeBinaryOperationMODTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let f_source: *const i8 = c"function f(x, y) { return x < y; };".as_ptr();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile function f and collect to type feedback to insert compare ic
            // call in the optimized code.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.toString = function () {  if (deopt) { count++; %DeoptimizeFunction(f); } return 'b'};".as_ptr());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                f_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%PrepareFunctionForOptimization(f);for (var i = 0; i < 5; i++) {  f('a', new X());};".as_ptr(),
            );
            // Compile an optimized version of f.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(f);f('a', new X());".as_ptr(),
            );
            check!(
                !isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )) || JSFunction::has_attached_optimized_code(
                    DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                        .arrow()
                        .arrow()
                        .arrow(),
                    IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                ),
                c"!i_isolate()->use_optimizer() || GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
            );
            // Call f and force deoptimization while processing the comparison.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"deopt = true;var result = f('a', new X());".as_ptr(),
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            1,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check!(
            Value::is_true(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )))),
                WithContextMixinVtable::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::context(
                    this as *const WithContextMixinVtable<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"result".as_ptr()
                ))
            )))),
            c"context() ->Global() ->Get(context(), NewString(\"result\")) .ToLocalChecked() ->IsTrue()"
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_compare_test_test_info() {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeCompare".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 535);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 535), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 535), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_compare_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_COMPARE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeCompareTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Functions to generate load/store/keyed load/keyed store IC calls.
        let f1_source: *const i8 = c"function f1(x) { return x.y; };".as_ptr();
        let g1_source: *const i8 = c"function g1(x) { x.y = 1; };".as_ptr();
        let f2_source: *const i8 = c"function f2(x, y) { return x[y]; };".as_ptr();
        let g2_source: *const i8 = c"function g2(x, y) { x[y] = 1; };".as_ptr();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile functions and collect to type feedback to insert ic
            // calls in the optimized code.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.__defineGetter__('y', function () {  if (deopt) { count++; %DeoptimizeFunction(f1); };  return 13;});X.prototype.__defineSetter__('y', function () {  if (deopt) { count++; %DeoptimizeFunction(g1); };});X.prototype.__defineGetter__('z', function () {  if (deopt) { count++; %DeoptimizeFunction(f2); };  return 13;});X.prototype.__defineSetter__('z', function () {  if (deopt) { count++; %DeoptimizeFunction(g2); };});".as_ptr());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                f1_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                g1_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                f2_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                g2_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"%PrepareFunctionForOptimization(f1);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(g1);%PrepareFunctionForOptimization(g2);for (var i = 0; i < 5; i++) {  f1(new X());  g1(new X());  f2(new X(), 'z');  g2(new X(), 'z');};".as_ptr());
            // Compile an optimized version of the functions.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(f1);f1(new X());".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(g1);g1(new X());".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(f2);f2(new X(), 'z');".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(g2);g2(new X(), 'z');".as_ptr(),
            );
            if isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) {
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f1".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g1".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f2".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g2".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
                );
            }
            // Call functions and force deoptimization while processing the ics.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"deopt = true;var result = f1(new X());g1(new X());f2(new X(), 'z');g2(new X(), 'z');".as_ptr(),
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f1".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g1".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f2".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g2".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(
            4,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            13,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_test_test_info() {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeLoadICStoreIC".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 585);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 585), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 585), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) =
            &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_TEST_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
    type_info: std::ptr::null(),
    slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTestVtable {
        destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest::destroy,
        delete: |p0| unsafe {
            DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest {
    pub base: DeoptimizationDisableConcurrentRecompilationTest,
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        // Functions to generate load/store/keyed load/keyed store IC calls.
        let f1_source: *const i8 = c"function f1(x) { return x.y; };".as_ptr();
        let g1_source: *const i8 = c"function g1(x) { x.y = 1; };".as_ptr();
        let f2_source: *const i8 = c"function f2(x, y) { return x[y]; };".as_ptr();
        let g2_source: *const i8 = c"function g2(x, y) { x[y] = 1; };".as_ptr();
        {
            let _options = rt::scoped(AllowNativesSyntaxNoInlining::new());
            // Compile functions and collect to type feedback to insert ic
            // calls in the optimized code.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var count = 0;var result = 0;var deopt = false;function X() { };X.prototype.__defineGetter__('y', function () {  g1(this);  return 13;});X.prototype.__defineSetter__('y', function () {  f2(this, 'z');});X.prototype.__defineGetter__('z', function () {  g2(this, 'z');});X.prototype.__defineSetter__('z', function () {  if (deopt) {    count++;    %DeoptimizeFunction(f1);    %DeoptimizeFunction(g1);    %DeoptimizeFunction(f2);    %DeoptimizeFunction(g2); };});".as_ptr());
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                f1_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                g1_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                f2_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                g2_source,
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"%PrepareFunctionForOptimization(f1);%PrepareFunctionForOptimization(f2);%PrepareFunctionForOptimization(g1);%PrepareFunctionForOptimization(g2);for (var i = 0; i < 5; i++) {  f1(new X());  g1(new X());  f2(new X(), 'z');  g2(new X(), 'z');};".as_ptr());
            // Compile an optimized version of the functions.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(f1);f1(new X());".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(g1);g1(new X());".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(f2);f2(new X(), 'z');".as_ptr(),
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"%OptimizeFunctionOnNextCall(g2);g2(new X(), 'z');".as_ptr(),
            );
            if isolate::Isolate::use_optimizer(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )) {
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f1".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g1".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f2".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
                );
                check!(
                    JSFunction::has_attached_optimized_code(
                        DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g2".as_ptr())
                            .arrow()
                            .arrow()
                            .arrow(),
                        IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
                );
            }
            // Call functions and force deoptimization while processing the ics.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"deopt = true;var result = f1(new X());".as_ptr(),
            );
        }
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<isolate::Isolate>());
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f1".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g1".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"g1\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"f2".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"f2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check!(
            !JSFunction::has_attached_optimized_code(
                DeoptimizationTest::get_js_function(this as *mut DeoptimizationTest, c"g2".as_ptr())
                    .arrow()
                    .arrow()
                    .arrow(),
                IsolateForSandbox::new::<isolate::Isolate>(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            ),
            c"!GetJSFunction(\"g2\")->HasAttachedOptimizedCode(i_isolate())"
        );
        check_js_int32(
            1,
            c"count".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        check_js_int32(
            13,
            c"result".as_ptr(),
            WithContextMixinVtable::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::context(
                this as *const WithContextMixinVtable<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
    }
}

pub static DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_nested_test_test_info()
 {
    *DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"DeoptimizationDisableConcurrentRecompilationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(t.live(), c"DeoptimizeLoadICStoreICNested".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::construct(t_2.p(), {
                <basic_string<i8>>::construct_with_s(t_3.p(), c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 673);
            t_2.live()
        }, get_type_id_deoptimization_disable_concurrent_recompilation_test(), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_set_up_case_or_suite_deoptimization_disable_concurrent_recompilation_test(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 673), SuiteApiResolver::<DeoptimizationDisableConcurrentRecompilationTest>::get_tear_down_case_or_suite(c"../../test/unittests/deoptimizer/deoptimization-unittest.cc".as_ptr(), 673), UniquePtrDeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest::release({
            *t_4.p() = make_unique::<TestFactoryImplVtable<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest>>(TestFactoryImplVtable::<DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest>::new_deoptimization_disable_concurrent_recompilation_test_deoptimize_load_ic_store_ic_nested_test());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::construct(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
        *(this as *mut *const rt::Table) = &raw const DEOPTIMIZATION_DISABLE_CONCURRENT_RECOMPILATION_TEST_DEOPTIMIZE_LOAD_IC_STORE_IC_NESTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeoptimizationDisableConcurrentRecompilationTest::destroy(
            this as *mut DeoptimizationDisableConcurrentRecompilationTest,
        );
    }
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
        type_info: std::ptr::null(),
        slots: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTestVtable {
            destroy: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest::destroy,
            delete: |p0| unsafe {
                DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DeoptimizationDisableConcurrentRecompilationTestDeoptimizeLoadICStoreICNestedTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
