// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-deopt-unittest.cc

use std::ptr;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrRunDeoptTestDeoptExceptionHandlerCatchTest, UniquePtrRunDeoptTestDeoptExceptionHandlerFinallyTest,
    UniquePtrRunDeoptTestDeoptSimpleInExprTest, UniquePtrRunDeoptTestDeoptSimpleTest,
    UniquePtrRunDeoptTestDeoptTrivialTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::validate_callback_info_value;
use crate::src::base::logging::check;
use crate::src::execution::frames::JavaScriptStackFrameIterator;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::test_::unittests::compiler::function_tester::FunctionTester;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_run_deopt_test;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithContext, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn is_optimized(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::local!(it = JavaScriptStackFrameIterator::construct(info.get_isolate().cast()));
    let frame = it.frame();
    Ptr::to(&mut info.get_return_value()).set_bool(frame.is_turbofan());
}

pub unsafe fn is_optimized_plain(p0: *const FunctionCallbackInfo<Value>) { is_optimized(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunDeoptTest {
    pub base: TestWithContext,
}

rt::derives!(RunDeoptTest, base: TestWithContext);

impl RunDeoptTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_DEOPT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }

    #[inline]
    pub unsafe fn install_is_optimized_helper(&self, isolate: Ptr<Isolate>) {
        let context = isolate.get_current_context();
        let t = FunctionTemplate::make(
            isolate,
            Some(is_optimized_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        check!(Ptr::to(&mut context.global().set(context, Local::from_local(TestWithIsolate::new_string(self, c"IsOptimized".p())), Local::from_local_function(Ptr::to(&mut t.get_function(context)).to_local_checked()))).from_just_move(), c"context->Global() ->Set(context, NewString(\"IsOptimized\"), t->GetFunction(context).ToLocalChecked()) .FromJust()");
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
    type_info: ptr::null(),
    slots: RunDeoptTestVtable {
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
pub struct RunDeoptTestDeoptSimpleTest {
    pub base: RunDeoptTest,
}

rt::derives!(RunDeoptTestDeoptSimpleTest, base: RunDeoptTest);

impl RunDeoptTestDeoptSimpleTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function f(a) {  var b = 1;  if (!IsOptimized()) return 0;  %DeoptimizeFunction(f);  if (IsOptimized()) return 0;  return a + b;})".p(), 0));
        self.install_is_optimized_helper(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        t.check_call_with_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunDeoptTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DeoptSimple".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunDeoptTestDeoptSimpleTest>(
                    TestFactoryImpl::<RunDeoptTestDeoptSimpleTest>::new_run_deopt_test_deopt_simple_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunDeoptTestDeoptSimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunDeoptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_DEOPT_TEST_DEOPT_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunDeoptTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: RunDeoptTestDeoptSimpleTestVtable {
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
pub struct RunDeoptTestDeoptSimpleInExprTest {
    pub base: RunDeoptTest,
}

rt::derives!(RunDeoptTestDeoptSimpleInExprTest, base: RunDeoptTest);

impl RunDeoptTestDeoptSimpleInExprTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function f(a) {  var b = 1;  var c = 2;  if (!IsOptimized()) return 0;  var d = b + (%DeoptimizeFunction(f), c);  if (IsOptimized()) return 0;  return d + a;})".p(), 0));
        self.install_is_optimized_helper(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        t.check_call_with_object(
            DirectHandle::from_handle(t.new_number(6.0)),
            DirectHandle::from_handle(t.new_number(3.0)),
        );
    }
}

pub static RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_simple_in_expr_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunDeoptTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DeoptSimpleInExpr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    51,
                ))
                .0,
            ),
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                51,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                51,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunDeoptTestDeoptSimpleInExprTest>(
                    TestFactoryImpl::<RunDeoptTestDeoptSimpleInExprTest>::new_run_deopt_test_deopt_simple_in_expr_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunDeoptTestDeoptSimpleInExprTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunDeoptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_DEOPT_TEST_DEOPT_SIMPLE_IN_EXPR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunDeoptTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunDeoptTestDeoptSimpleInExprTestVtable {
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
pub struct RunDeoptTestDeoptExceptionHandlerCatchTest {
    pub base: RunDeoptTest,
}

rt::derives!(RunDeoptTestDeoptExceptionHandlerCatchTest, base: RunDeoptTest);

impl RunDeoptTestDeoptExceptionHandlerCatchTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function f() {  var is_opt = IsOptimized;  try {    DeoptAndThrow(f);  } catch (e) {    return is_opt();  }})".p(), 0));
        TestWithIsolate::try_run_js(self, c"function DeoptAndThrow(f) { %DeoptimizeFunction(f); throw 0; }".p());
        self.install_is_optimized_helper(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        t.check_call(DirectHandle::from_handle(t.false_value()));
    }
}

pub static RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_exception_handler_catch_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunDeoptTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptExceptionHandlerCatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-deopt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 68)).0), get_type_id_run_deopt_test(), SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-deopt-unittest.cc".p(), 68), SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-deopt-unittest.cc".p(), 68), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunDeoptTestDeoptExceptionHandlerCatchTest>(TestFactoryImpl::<RunDeoptTestDeoptExceptionHandlerCatchTest>::new_run_deopt_test_deopt_exception_handler_catch_test())).0).release().cast())
    };
}

impl RunDeoptTestDeoptExceptionHandlerCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunDeoptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunDeoptTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunDeoptTestDeoptExceptionHandlerCatchTestVtable {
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
pub struct RunDeoptTestDeoptExceptionHandlerFinallyTest {
    pub base: RunDeoptTest,
}

rt::derives!(RunDeoptTestDeoptExceptionHandlerFinallyTest, base: RunDeoptTest);

impl RunDeoptTestDeoptExceptionHandlerFinallyTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), c"(function f() {  var is_opt = IsOptimized;  try {    DeoptAndThrow(f);  } finally {    return is_opt();  }})".p(), 0));
        TestWithIsolate::try_run_js(self, c"function DeoptAndThrow(f) { %DeoptimizeFunction(f); throw 0; }".p());
        self.install_is_optimized_helper(
            WithIsolateMixin::<TestWithPlatform, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        t.check_call(DirectHandle::from_handle(t.false_value()));
    }
}

pub static RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_exception_handler_finally_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunDeoptTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptExceptionHandlerFinally".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-deopt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 86)).0), get_type_id_run_deopt_test(), SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-deopt-unittest.cc".p(), 86), SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-deopt-unittest.cc".p(), 86), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunDeoptTestDeoptExceptionHandlerFinallyTest>(TestFactoryImpl::<RunDeoptTestDeoptExceptionHandlerFinallyTest>::new_run_deopt_test_deopt_exception_handler_finally_test())).0).release().cast())
    };
}

impl RunDeoptTestDeoptExceptionHandlerFinallyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunDeoptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_DEOPT_TEST_DEOPT_EXCEPTION_HANDLER_FINALLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunDeoptTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RunDeoptTestDeoptExceptionHandlerFinallyTestVtable {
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
pub struct RunDeoptTestDeoptTrivialTest {
    pub base: RunDeoptTest,
}

rt::derives!(RunDeoptTestDeoptTrivialTest, base: RunDeoptTest);

impl RunDeoptTestDeoptTrivialTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function foo() {  %DeoptimizeFunction(foo);  return 1;})".p(),
                0
            )
        );
        t.check_call(DirectHandle::from_handle(t.new_number(1.0)));
    }
}

pub static RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_deopt_test_deopt_trivial_test_test_info() {
    *RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunDeoptTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DeoptTrivial".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    104,
                ))
                .0,
            ),
            get_type_id_run_deopt_test(),
            SuiteApiResolver::<RunDeoptTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                104,
            ),
            SuiteApiResolver::<RunDeoptTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-deopt-unittest.cc".p(),
                104,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunDeoptTestDeoptTrivialTest>(
                    TestFactoryImpl::<RunDeoptTestDeoptTrivialTest>::new_run_deopt_test_deopt_trivial_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunDeoptTestDeoptTrivialTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RunDeoptTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_DEOPT_TEST_DEOPT_TRIVIAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RunDeoptTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: RunDeoptTestDeoptTrivialTestVtable {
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
