// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/run-jsexceptions-unittest.cc

use std::ptr;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::just;
use crate::lib::memory::{
    UniquePtrRunJSExceptionsTestCatchBreakTest, UniquePtrRunJSExceptionsTestCatchCallTest,
    UniquePtrRunJSExceptionsTestCatchNestedTest, UniquePtrRunJSExceptionsTestCatchTest,
    UniquePtrRunJSExceptionsTestDeoptCatchTest, UniquePtrRunJSExceptionsTestDeoptFinallyReThrowTest,
    UniquePtrRunJSExceptionsTestDeoptFinallyReturnTest, UniquePtrRunJSExceptionsTestDeoptTryTest,
    UniquePtrRunJSExceptionsTestFinallyBreakTest, UniquePtrRunJSExceptionsTestFinallyTest,
    UniquePtrRunJSExceptionsTestThrowMessageDirectlyTest, UniquePtrRunJSExceptionsTestThrowMessageIndirectlyTest,
    UniquePtrRunJSExceptionsTestThrowMessagePositionTest, UniquePtrRunJSExceptionsTestThrowTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq};
use crate::src::handles::handles::DirectHandle;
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
pub struct RunJSExceptionsTestThrowTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestThrowTest, base: TestWithContext);

impl RunJSExceptionsTestThrowTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                c"(function(a,b) { if (a) { throw b; } else { return b; }})".p(),
                0
            )
        );
        t.check_throws_with_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle_js_object(t.new_object(c"new Error".p())),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle(t.new_number(23.0)),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.new_number(23.0)),
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Throw".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    15,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                15,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                15,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestThrowTest>(
                    TestFactoryImpl::<RunJSExceptionsTestThrowTest>::new_run_js_exceptions_test_throw_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestThrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_TEST_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTestThrowTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSExceptionsTestThrowTestVtable {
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
pub struct RunJSExceptionsTestThrowMessagePositionTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestThrowMessagePositionTest, base: TestWithContext);

impl RunJSExceptionsTestThrowMessagePositionTest {
    pub unsafe fn test_body(&self) {
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), *TEST_BODY_SRC.p(), 0));
        let context = TestWithIsolate::isolate(self).get_current_context();
        let mut message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.new_number(1.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        check_eq!(
            2,
            message.get_line_number(context).from_maybe(Ptr::to(&mut -1)),
            c"2 == message->GetLineNumber(context).FromMaybe(-1)"
        );
        check_eq!(40, message.get_start_position(), c"40 == message->GetStartPosition()");
        message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        check_eq!(
            3,
            message.get_line_number(context).from_maybe(Ptr::to(&mut -1)),
            c"3 == message->GetLineNumber(context).FromMaybe(-1)"
        );
        check_eq!(67, message.get_start_position(), c"67 == message->GetStartPosition()");
        message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.new_number(3.0)),
            DirectHandle::from_handle(t.undefined()),
        );
        check_eq!(
            4,
            message.get_line_number(context).from_maybe(Ptr::to(&mut -1)),
            c"4 == message->GetLineNumber(context).FromMaybe(-1)"
        );
        check_eq!(95, message.get_start_position(), c"95 == message->GetStartPosition()");
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_throw_message_position_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThrowMessagePosition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 23), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestThrowMessagePositionTest>(TestFactoryImpl::<RunJSExceptionsTestThrowMessagePositionTest>::new_run_js_exceptions_test_throw_message_position_test())).0).release().cast())
    };
}

pub static TEST_BODY_SRC: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"(function(a, b) {        \n  if (a == 1) throw 1;   \n  if (a == 2) {throw 2}  \n  if (a == 3) {0;throw 3}\n  throw 4;               \n})                       ".as_ptr()));

impl RunJSExceptionsTestThrowMessagePositionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessagePositionTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowMessagePositionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_POSITION_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestThrowMessagePositionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestThrowMessagePositionTestVtable {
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
pub struct RunJSExceptionsTestThrowMessageDirectlyTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestThrowMessageDirectlyTest, base: TestWithContext);

impl RunJSExceptionsTestThrowMessageDirectlyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_BODY_SRC.p(),
                0
            )
        );
        let context = TestWithIsolate::isolate(self).get_current_context();
        let t_2 = just(true);
        let mut message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle_string(t.new_string(c"Wat?".p())),
        );
        check!(
            t_2.eq(Ptr::to(
                &mut message
                    .get()
                    .equals(context, Local::from_local(TestWithIsolate::new_string(self, c"Uncaught Error: Wat?".p())))
            )),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Error: Wat?\"))"
        );
        message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle_string(t.new_string(c"Kaboom!".p())),
        );
        check!(
            t_2.eq(Ptr::to(
                &mut message
                    .get()
                    .equals(context, Local::from_local(TestWithIsolate::new_string(self, c"Uncaught Kaboom!".p())))
            )),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Kaboom!\"))"
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_throw_message_directly_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThrowMessageDirectly".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 48)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 48), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 48), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestThrowMessageDirectlyTest>(TestFactoryImpl::<RunJSExceptionsTestThrowMessageDirectlyTest>::new_run_js_exceptions_test_throw_message_directly_test())).0).release().cast())
    };
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_TEST_BODY_SRC: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"(function(a, b) {  if (a) { throw b; } else { throw new Error(b); }})".as_ptr()));

impl RunJSExceptionsTestThrowMessageDirectlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessageDirectlyTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowMessageDirectlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_DIRECTLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestThrowMessageDirectlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestThrowMessageDirectlyTestVtable {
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
pub struct RunJSExceptionsTestThrowMessageIndirectlyTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestThrowMessageIndirectlyTest, base: TestWithContext);

impl RunJSExceptionsTestThrowMessageIndirectlyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            t = FunctionTester::construct(
                TestWithIsolate::i_isolate(self),
                *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_BODY_SRC.p(),
                0
            )
        );
        let context = TestWithIsolate::isolate(self).get_current_context();
        let t_2 = just(true);
        let mut message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle_string(t.new_string(c"Wat?".p())),
        );
        check!(
            t_2.eq(Ptr::to(
                &mut message
                    .get()
                    .equals(context, Local::from_local(TestWithIsolate::new_string(self, c"Uncaught Error: Wat?".p())))
            )),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Error: Wat?\"))"
        );
        message = t.check_throws_return_message_with_object(
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle_string(t.new_string(c"Kaboom!".p())),
        );
        check!(
            t_2.eq(Ptr::to(
                &mut message
                    .get()
                    .equals(context, Local::from_local(TestWithIsolate::new_string(self, c"Uncaught Kaboom!".p())))
            )),
            c"t == message->Get()->Equals(context, NewString(\"Uncaught Kaboom!\"))"
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_throw_message_indirectly_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThrowMessageIndirectly".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 66), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestThrowMessageIndirectlyTest>(TestFactoryImpl::<RunJSExceptionsTestThrowMessageIndirectlyTest>::new_run_js_exceptions_test_throw_message_indirectly_test())).0).release().cast())
    };
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_TEST_BODY_SRC: rt::Global<Ptr<i8>> = rt::Global::new(Ptr::new(c"(function(a, b) {  try {    if (a) { throw b; } else { throw new Error(b); }  } finally {    try { throw 'clobber'; } catch (e) { 'unclobber'; }  }})".as_ptr()));

impl RunJSExceptionsTestThrowMessageIndirectlyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestThrowMessageIndirectlyTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestThrowMessageIndirectlyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_THROW_MESSAGE_INDIRECTLY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestThrowMessageIndirectlyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestThrowMessageIndirectlyTestVtable {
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
pub struct RunJSExceptionsTestCatchTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestCatchTest, base: TestWithContext);

impl RunJSExceptionsTestCatchTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  try {    r += 'A-';    throw 'B-';  } catch (e) {    r += e;  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call(DirectHandle::from_handle_string(t.new_string(c"-A-B-".p())));
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Catch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    88,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                88,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                88,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestCatchTest>(
                    TestFactoryImpl::<RunJSExceptionsTestCatchTest>::new_run_js_exceptions_test_catch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_TEST_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTestCatchTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSExceptionsTestCatchTestVtable {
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
pub struct RunJSExceptionsTestCatchNestedTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestCatchNestedTest, base: TestWithContext);

impl RunJSExceptionsTestCatchNestedTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  try {    r += 'A-';    throw 'C-';  } catch (e) {    try {      throw 'B-';    } catch (e) {      r += e;    }    r += e;  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call(DirectHandle::from_handle_string(t.new_string(c"-A-B-C-".p())));
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_nested_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CatchNested".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    105,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                105,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                105,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestCatchNestedTest>(
                    TestFactoryImpl::<RunJSExceptionsTestCatchNestedTest>::new_run_js_exceptions_test_catch_nested_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestCatchNestedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchNestedTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchNestedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_NESTED_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestCatchNestedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestCatchNestedTestVtable {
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
pub struct RunJSExceptionsTestCatchBreakTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestCatchBreakTest, base: TestWithContext);

impl RunJSExceptionsTestCatchBreakTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  L: try {    r += 'A-';    if (a) break L;    r += 'B-';    throw 'C-';  } catch (e) {    if (b) break L;    r += e;  }  r += 'D-';  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-D-".p())),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-B-D-".p())),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-B-C-D-".p())),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_break_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CatchBreak".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    127,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                127,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                127,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestCatchBreakTest>(
                    TestFactoryImpl::<RunJSExceptionsTestCatchBreakTest>::new_run_js_exceptions_test_catch_break_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestCatchBreakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchBreakTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestCatchBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestCatchBreakTestVtable {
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
pub struct RunJSExceptionsTestCatchCallTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestCatchCallTest, base: TestWithContext);

impl RunJSExceptionsTestCatchCallTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(fun) {  var r = '-';  try {    r += 'A-';    return r + 'B-' + fun();  } catch (e) {    r += e;  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        TestWithIsolate::try_run_js(self, c"function thrower() { throw 'T-'; }".p());
        t.check_call_with_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-T-".p())),
            DirectHandle::from_handle_js_function(t.new_function(c"thrower".p())),
        );
        TestWithIsolate::try_run_js(self, c"function returner() { return 'R-'; }".p());
        t.check_call_with_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-B-R-".p())),
            DirectHandle::from_handle_js_function(t.new_function(c"returner".p())),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_catch_call_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CatchCall".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    150,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                150,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                150,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestCatchCallTest>(
                    TestFactoryImpl::<RunJSExceptionsTestCatchCallTest>::new_run_js_exceptions_test_catch_call_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestCatchCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestCatchCallTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestCatchCallTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestCatchCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_CATCH_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestCatchCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestCatchCallTestVtable {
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
pub struct RunJSExceptionsTestFinallyTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestFinallyTest, base: TestWithContext);

impl RunJSExceptionsTestFinallyTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  try {    r += 'A-';  } finally {    r += 'B-';  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call(DirectHandle::from_handle_string(t.new_string(c"-A-B-".p())));
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_finally_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Finally".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    170,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                170,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                170,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestFinallyTest>(
                    TestFactoryImpl::<RunJSExceptionsTestFinallyTest>::new_run_js_exceptions_test_finally_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestFinallyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestFinallyTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestFinallyTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestFinallyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_TEST_VTABLE: rt::Const<(rt::VTable<RunJSExceptionsTestFinallyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunJSExceptionsTestFinallyTestVtable {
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
pub struct RunJSExceptionsTestFinallyBreakTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestFinallyBreakTest, base: TestWithContext);

impl RunJSExceptionsTestFinallyBreakTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function(a,b) {  var r = '-';  L: try {    r += 'A-';    if (a) return r;    r += 'B-';    if (b) break L;    r += 'C-';  } finally {    r += 'D-';  }  return r;})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-".p())),
            DirectHandle::from_handle(t.true_value()),
            DirectHandle::from_handle(t.false_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-B-D-".p())),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.true_value()),
        );
        t.check_call_with_object_and_object(
            DirectHandle::from_handle_string(t.new_string(c"-A-B-C-D-".p())),
            DirectHandle::from_handle(t.false_value()),
            DirectHandle::from_handle(t.false_value()),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_finally_break_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"FinallyBreak".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 186)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 186), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 186), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestFinallyBreakTest>(TestFactoryImpl::<RunJSExceptionsTestFinallyBreakTest>::new_run_js_exceptions_test_finally_break_test())).0).release().cast())
    };
}

impl RunJSExceptionsTestFinallyBreakTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestFinallyBreakTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestFinallyBreakTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_FINALLY_BREAK_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestFinallyBreakTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestFinallyBreakTestVtable {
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
pub struct RunJSExceptionsTestDeoptTryTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestDeoptTryTest, base: TestWithContext);

impl RunJSExceptionsTestDeoptTryTest {
    pub unsafe fn test_body(&self) {
        let src =
            c"(function f(a) {  try {    %DeoptimizeFunction(f);    throw a;  } catch (e) {    return e + 1;  }})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_try_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DeoptTry".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    208,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                208,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                208,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestDeoptTryTest>(
                    TestFactoryImpl::<RunJSExceptionsTestDeoptTryTest>::new_run_js_exceptions_test_deopt_try_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestDeoptTryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptTryTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptTryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_TRY_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptTryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestDeoptTryTestVtable {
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
pub struct RunJSExceptionsTestDeoptCatchTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestDeoptCatchTest, base: TestWithContext);

impl RunJSExceptionsTestDeoptCatchTest {
    pub unsafe fn test_body(&self) {
        let src =
            c"(function f(a) {  try {    throw a;  } catch (e) {    %DeoptimizeFunction(f);    return e + 1;  }})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_catch_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DeoptCatch".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    223,
                ))
                .0,
            ),
            get_type_id_test_with_context(),
            SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                223,
            ),
            SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(),
                223,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestDeoptCatchTest>(
                    TestFactoryImpl::<RunJSExceptionsTestDeoptCatchTest>::new_run_js_exceptions_test_deopt_catch_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RunJSExceptionsTestDeoptCatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptCatchTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptCatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_CATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptCatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestDeoptCatchTestVtable {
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
pub struct RunJSExceptionsTestDeoptFinallyReturnTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestDeoptFinallyReturnTest, base: TestWithContext);

impl RunJSExceptionsTestDeoptFinallyReturnTest {
    pub unsafe fn test_body(&self) {
        let src =
            c"(function f(a) {  try {    throw a;  } finally {    %DeoptimizeFunction(f);    return a + 1;  }})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_call_with_object(
            DirectHandle::from_handle(t.new_number(2.0)),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_finally_return_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptFinallyReturn".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 238)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 238), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 238), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestDeoptFinallyReturnTest>(TestFactoryImpl::<RunJSExceptionsTestDeoptFinallyReturnTest>::new_run_js_exceptions_test_deopt_finally_return_test())).0).release().cast())
    };
}

impl RunJSExceptionsTestDeoptFinallyReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptFinallyReturnTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptFinallyReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestDeoptFinallyReturnTestVtable {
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
pub struct RunJSExceptionsTestDeoptFinallyReThrowTest {
    pub base: TestWithContext,
}

rt::derives!(RunJSExceptionsTestDeoptFinallyReThrowTest, base: TestWithContext);

impl RunJSExceptionsTestDeoptFinallyReThrowTest {
    pub unsafe fn test_body(&self) {
        let src = c"(function f(a) {  try {    throw a;  } finally {    %DeoptimizeFunction(f);  }})".p();
        rt::local!(t = FunctionTester::construct(TestWithIsolate::i_isolate(self), src, 0));
        t.check_throws_with_object(
            DirectHandle::from_handle_js_object(t.new_object(c"new Error".p())),
            DirectHandle::from_handle(t.new_number(1.0)),
        );
    }
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_run_js_exceptions_test_deopt_finally_re_throw_test_test_info() {
    *RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RunJSExceptionsTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptFinallyReThrow".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 253)).0), get_type_id_test_with_context(), SuiteApiResolver::<TestWithContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 253), SuiteApiResolver::<TestWithContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/run-jsexceptions-unittest.cc".p(), 253), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRunJSExceptionsTestDeoptFinallyReThrowTest>(TestFactoryImpl::<RunJSExceptionsTestDeoptFinallyReThrowTest>::new_run_js_exceptions_test_deopt_finally_re_throw_test())).0).release().cast())
    };
}

impl RunJSExceptionsTestDeoptFinallyReThrowTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithContext::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithContext::destroy_test_with_isolate_with_isolate_scope_mixin(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunJSExceptionsTestDeoptFinallyReThrowTestVtable {
    pub destroy: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub delete: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub set_up: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub tear_down: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub test_body: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest),
    pub setup: unsafe fn(*mut RunJSExceptionsTestDeoptFinallyReThrowTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static RUN_JS_EXCEPTIONS_TEST_DEOPT_FINALLY_RE_THROW_TEST_VTABLE: rt::Const<(
    rt::VTable<RunJSExceptionsTestDeoptFinallyReThrowTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RunJSExceptionsTestDeoptFinallyReThrowTestVtable {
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
