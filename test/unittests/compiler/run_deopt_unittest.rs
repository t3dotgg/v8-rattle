// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-deopt-unittest.cc

use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRunDeoptTestDeoptExceptionHandlerCatchTest, UniquePtrRunDeoptTestDeoptExceptionHandlerFinallyTest,
    UniquePtrRunDeoptTestDeoptSimpleInExprTest, UniquePtrRunDeoptTestDeoptSimpleTest,
    UniquePtrRunDeoptTestDeoptTrivialTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::check;
use crate::src::execution::frames::{JavaScriptFrame, JavaScriptStackFrameIterator};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_deopt_test;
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

pub unsafe fn is_optimized(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::local!(
        it = JavaScriptStackFrameIterator::construct(FunctionCallbackInfo::<Value>::get_isolate(info) as *mut Isolate)
    );
    let frame = JavaScriptStackFrameIterator::frame(it);
    ReturnValue::<Value>::set_bool(
        &mut FunctionCallbackInfo::<Value>::get_return_value(info),
        JavaScriptFrame::is_turbofan(frame),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest {
    pub base: WithContextMixinVtable<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl RunDeoptTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithContextMixinVtable::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithContextMixinVtable<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const RUN_DEOPT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub unsafe fn install_is_optimized_helper(this: *mut Self, isolate: *mut v8_isolate::Isolate) {
        let context = v8_isolate::Isolate::get_current_context(isolate);
        let t = FunctionTemplate::make(
            isolate,
            Some(is_optimized),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        check!(Maybe::<bool>::from_just_mut(&mut Object::set(Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))), context, Local::<Value>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"IsOptimized".as_ptr())), Local::<Value>::from_local_function(MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const t), context))))), c"context->Global() ->Set(context, NewString(\"IsOptimized\"), t->GetFunction(context).ToLocalChecked()) .FromJust()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestVtable {
    pub destroy: unsafe fn(*mut RunDeoptTest),
    pub delete: unsafe fn(*mut RunDeoptTest),
    pub set_up: unsafe fn(*mut RunDeoptTest),
    pub tear_down: unsafe fn(*mut RunDeoptTest),
    pub test_body: unsafe fn(*mut RunDeoptTest),
    pub setup: unsafe fn(*mut RunDeoptTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_DEOPT_TEST_VTABLE: rt::Const<(rt::VTable<RunDeoptTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTestVtable {
        destroy: RunDeoptTest::destroy,
        delete: |p0| unsafe {
            RunDeoptTest::destroy(p0);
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
pub struct RunDeoptTestDeoptSimpleTest {
    pub base: RunDeoptTest,
}

impl RunDeoptTestDeoptSimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function f(a) {  var b = 1;  if (!IsOptimized()) return 0;  %DeoptimizeFunction(f);  if (IsOptimized()) return 0;  return a + b;})".as_ptr(), 0));
        RunDeoptTest::install_is_optimized_helper(
            this as *mut RunDeoptTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<objects::Object>::from_handle(FunctionTester::new_number(t, 2.0)),
            DirectHandle::<objects::Object>::from_handle(FunctionTester::new_number(t, 1.0)),
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunDeoptTestDeoptSimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptSimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrRunDeoptTestDeoptSimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunDeoptTestDeoptSimpleTest>>(
                    TestFactoryImplVtable::<RunDeoptTestDeoptSimpleTest>::new_run_deopt_test_deopt_simple_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTestDeoptSimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunDeoptTest::construct(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_DEOPT_TEST_DEOPT_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunDeoptTest::destroy(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptSimpleTestVtable {
    pub destroy: unsafe fn(*mut RunDeoptTestDeoptSimpleTest),
    pub delete: unsafe fn(*mut RunDeoptTestDeoptSimpleTest),
    pub set_up: unsafe fn(*mut RunDeoptTestDeoptSimpleTest),
    pub tear_down: unsafe fn(*mut RunDeoptTestDeoptSimpleTest),
    pub test_body: unsafe fn(*mut RunDeoptTestDeoptSimpleTest),
    pub setup: unsafe fn(*mut RunDeoptTestDeoptSimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_DEOPT_TEST_DEOPT_SIMPLE_TEST_VTABLE: rt::Const<(rt::VTable<RunDeoptTestDeoptSimpleTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunDeoptTestDeoptSimpleTestVtable {
            destroy: RunDeoptTestDeoptSimpleTest::destroy,
            delete: |p0| unsafe {
                RunDeoptTestDeoptSimpleTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunDeoptTestDeoptSimpleTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptSimpleInExprTest {
    pub base: RunDeoptTest,
}

impl RunDeoptTestDeoptSimpleInExprTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function f(a) {  var b = 1;  var c = 2;  if (!IsOptimized()) return 0;  var d = b + (%DeoptimizeFunction(f), c);  if (IsOptimized()) return 0;  return d + a;})".as_ptr(), 0));
        RunDeoptTest::install_is_optimized_helper(
            this as *mut RunDeoptTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        FunctionTester::check_call_with_a(
            t,
            DirectHandle::<objects::Object>::from_handle(FunctionTester::new_number(t, 6.0)),
            DirectHandle::<objects::Object>::from_handle(FunctionTester::new_number(t, 3.0)),
        );
    }
}

pub static RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_simple_in_expr_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunDeoptTestDeoptSimpleInExprTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptSimpleInExpr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrRunDeoptTestDeoptSimpleInExprTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunDeoptTestDeoptSimpleInExprTest>>(TestFactoryImplVtable::<RunDeoptTestDeoptSimpleInExprTest>::new_run_deopt_test_deopt_simple_in_expr_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTestDeoptSimpleInExprTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunDeoptTest::construct(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunDeoptTest::destroy(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptSimpleInExprTestVtable {
    pub destroy: unsafe fn(*mut RunDeoptTestDeoptSimpleInExprTest),
    pub delete: unsafe fn(*mut RunDeoptTestDeoptSimpleInExprTest),
    pub set_up: unsafe fn(*mut RunDeoptTestDeoptSimpleInExprTest),
    pub tear_down: unsafe fn(*mut RunDeoptTestDeoptSimpleInExprTest),
    pub test_body: unsafe fn(*mut RunDeoptTestDeoptSimpleInExprTest),
    pub setup: unsafe fn(*mut RunDeoptTestDeoptSimpleInExprTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_VTABLE: rt::Const<(
    rt::VTable<RunDeoptTestDeoptSimpleInExprTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTestDeoptSimpleInExprTestVtable {
        destroy: RunDeoptTestDeoptSimpleInExprTest::destroy,
        delete: |p0| unsafe {
            RunDeoptTestDeoptSimpleInExprTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunDeoptTestDeoptSimpleInExprTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptExceptionHandlerCatchTest {
    pub base: RunDeoptTest,
}

impl RunDeoptTestDeoptExceptionHandlerCatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function f() {  var is_opt = IsOptimized;  try {    DeoptAndThrow(f);  } catch (e) {    return is_opt();  }})".as_ptr(), 0));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function DeoptAndThrow(f) { %DeoptimizeFunction(f); throw 0; }".as_ptr(),
        );
        RunDeoptTest::install_is_optimized_helper(
            this as *mut RunDeoptTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        FunctionTester::check_call(t, DirectHandle::<objects::Object>::from_handle(FunctionTester::false_value(t)));
    }
}

pub static RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_exception_handler_catch_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunDeoptTestDeoptExceptionHandlerCatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptExceptionHandlerCatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrRunDeoptTestDeoptExceptionHandlerCatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunDeoptTestDeoptExceptionHandlerCatchTest>>(TestFactoryImplVtable::<RunDeoptTestDeoptExceptionHandlerCatchTest>::new_run_deopt_test_deopt_exception_handler_catch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTestDeoptExceptionHandlerCatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunDeoptTest::construct(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunDeoptTest::destroy(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptExceptionHandlerCatchTestVtable {
    pub destroy: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerCatchTest),
    pub delete: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerCatchTest),
    pub set_up: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerCatchTest),
    pub tear_down: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerCatchTest),
    pub test_body: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerCatchTest),
    pub setup: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RunDeoptTestDeoptExceptionHandlerCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTestDeoptExceptionHandlerCatchTestVtable {
        destroy: RunDeoptTestDeoptExceptionHandlerCatchTest::destroy,
        delete: |p0| unsafe {
            RunDeoptTestDeoptExceptionHandlerCatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunDeoptTestDeoptExceptionHandlerCatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptExceptionHandlerFinallyTest {
    pub base: RunDeoptTest,
}

impl RunDeoptTestDeoptExceptionHandlerFinallyTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function f() {  var is_opt = IsOptimized;  try {    DeoptAndThrow(f);  } finally {    return is_opt();  }})".as_ptr(), 0));
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"function DeoptAndThrow(f) { %DeoptimizeFunction(f); throw 0; }".as_ptr(),
        );
        RunDeoptTest::install_is_optimized_helper(
            this as *mut RunDeoptTest,
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        );
        FunctionTester::check_call(t, DirectHandle::<objects::Object>::from_handle(FunctionTester::false_value(t)));
    }
}

pub static RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_exception_handler_finally_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunDeoptTestDeoptExceptionHandlerFinallyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptExceptionHandlerFinally".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                86,
            ),
            UniquePtrRunDeoptTestDeoptExceptionHandlerFinallyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunDeoptTestDeoptExceptionHandlerFinallyTest>>(TestFactoryImplVtable::<RunDeoptTestDeoptExceptionHandlerFinallyTest>::new_run_deopt_test_deopt_exception_handler_finally_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTestDeoptExceptionHandlerFinallyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunDeoptTest::construct(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunDeoptTest::destroy(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptExceptionHandlerFinallyTestVtable {
    pub destroy: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerFinallyTest),
    pub delete: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerFinallyTest),
    pub set_up: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerFinallyTest),
    pub tear_down: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerFinallyTest),
    pub test_body: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerFinallyTest),
    pub setup: unsafe fn(*mut RunDeoptTestDeoptExceptionHandlerFinallyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunDeoptTestDeoptExceptionHandlerFinallyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RunDeoptTestDeoptExceptionHandlerFinallyTestVtable {
        destroy: RunDeoptTestDeoptExceptionHandlerFinallyTest::destroy,
        delete: |p0| unsafe {
            RunDeoptTestDeoptExceptionHandlerFinallyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RunDeoptTestDeoptExceptionHandlerFinallyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptTrivialTest {
    pub base: RunDeoptTest,
}

impl RunDeoptTestDeoptTrivialTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        rt::local!(t = FunctionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), c"(function foo() {  %DeoptimizeFunction(foo);  return 1;})".as_ptr(), 0));
        FunctionTester::check_call(t, DirectHandle::<objects::Object>::from_handle(FunctionTester::new_number(t, 1.0)));
    }
}

pub static RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_trivial_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRunDeoptTestDeoptTrivialTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RunDeoptTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptTrivial".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrRunDeoptTestDeoptTrivialTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RunDeoptTestDeoptTrivialTest>>(
                    TestFactoryImplVtable::<RunDeoptTestDeoptTrivialTest>::new_run_deopt_test_deopt_trivial_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RunDeoptTestDeoptTrivialTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RunDeoptTest::construct(this as *mut RunDeoptTest);
        *(this as *mut *const rt::Table) =
            &raw const RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RunDeoptTest::destroy(this as *mut RunDeoptTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTestDeoptTrivialTestVtable {
    pub destroy: unsafe fn(*mut RunDeoptTestDeoptTrivialTest),
    pub delete: unsafe fn(*mut RunDeoptTestDeoptTrivialTest),
    pub set_up: unsafe fn(*mut RunDeoptTestDeoptTrivialTest),
    pub tear_down: unsafe fn(*mut RunDeoptTestDeoptTrivialTest),
    pub test_body: unsafe fn(*mut RunDeoptTestDeoptTrivialTest),
    pub setup: unsafe fn(*mut RunDeoptTestDeoptTrivialTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_VTABLE: rt::Const<(rt::VTable<RunDeoptTestDeoptTrivialTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunDeoptTestDeoptTrivialTestVtable {
            destroy: RunDeoptTestDeoptTrivialTest::destroy,
            delete: |p0| unsafe {
                RunDeoptTestDeoptTrivialTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: RunDeoptTestDeoptTrivialTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
