// Copyright 2009 the V8 project authors. All rights reserved.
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
// From test/unittests/execution/thread-termination-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::trace_trait::Trace;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::Locker;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{Integer, NewStringType, String, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrThreadTerminationTestErrorObjectAfterTerminationTest,
    UniquePtrThreadTerminationTestPostponeTerminateExceptionTest,
    UniquePtrThreadTerminationTestTerminateAndTryCallTest, UniquePtrThreadTerminationTestTerminateBigIntDivisionTest,
    UniquePtrThreadTerminationTestTerminateBigIntFromStringTest,
    UniquePtrThreadTerminationTestTerminateBigIntMultiplicationTest,
    UniquePtrThreadTerminationTestTerminateBigIntToStringTest,
    UniquePtrThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest,
    UniquePtrThreadTerminationTestTerminateConsoleTest,
    UniquePtrThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest,
    UniquePtrThreadTerminationTestTerminateGetBigIntDescriptionTest,
    UniquePtrThreadTerminationTestTerminateGetBigIntStringValueTest,
    UniquePtrThreadTerminationTestTerminateInApiMicrotaskTest, UniquePtrThreadTerminationTestTerminateInMicrotaskTest,
    UniquePtrThreadTerminationTestTerminateJsonStringifyTest,
    UniquePtrThreadTerminationTestTerminateLoadICExceptionTest,
    UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest,
    UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest,
    UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest,
    UniquePtrThreadTerminationTestTerminateOptimizedBigIntDivisionTest,
    UniquePtrThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest,
    UniquePtrThreadTerminationTestTerminateRegExpTest,
    UniquePtrThreadTerminationTestTerminationClearArrayJoinStackTest,
    UniquePtrThreadTerminationTestTerminationInInnerTryCallTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_gt, unreachable};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::Vector;
use crate::src::debug::debug_interface::{get_bigint_description, get_bigint_string_value, set_console_delegate};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::isolate;
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::objects;
use crate::test_::unittests::api::api_test_utils::compile_run_context;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_thread_termination_test;
use crate::test_::unittests::test_utils::TestWithIsolate;
use crate::testing::gmock_support::is_string;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::expect_that_5;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub static SEMAPHORE: rt::Global<Ptr<Semaphore>> = rt::Global::new(Ptr::null());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorThread {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(TerminatorThread, base: Thread);

impl TerminatorThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<isolate::Isolate>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"TerminatorThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TERMINATOR_THREAD_VTABLE));
        self.m().isolate = isolate.cast();
    }

    #[inline]
    pub unsafe fn run(&self) {
        (*SEMAPHORE.p()).wait();
        // We need this because is_execution_terminating accesses the main pointer
        // cage base through ReadOnlyRoots::address_at.
        check!(!self.isolate.is_execution_terminating(), c"!isolate_->IsExecutionTerminating()");
        self.isolate.terminate_execution();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorThreadVtable {
    pub destroy: unsafe fn(*mut TerminatorThread),
    pub delete: unsafe fn(*mut TerminatorThread),
    pub run: unsafe fn(*mut TerminatorThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TerminatorThread),
    pub dispatch: unsafe fn(*mut TerminatorThread),
}

impl rt::Destroy for TerminatorThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TerminatorThread) { TerminatorThread::destroy(&*this) }
}

pub static TERMINATOR_THREAD_VTABLE: rt::Const<(rt::VTable<TerminatorThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TerminatorThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
    },
},));

pub unsafe fn signal(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    (*SEMAPHORE.p()).signal();
}

pub unsafe fn signal_plain(p0: *const FunctionCallbackInfo<Value>) { signal(Ptr::new(p0)) }

pub unsafe fn compile_run(context: Local<Context>, source: Local<String>) -> MaybeLocal<Value> {
    let script = Ptr::to(&mut Script::compile(context, source, Ptr::null())).to_local_checked();
    script.run(context)
}

pub unsafe fn do_loop(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::object!(try_catch = TryCatch::construct(info.get_isolate()));
    check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
    let result = compile_run_context(info.get_isolate().get_current_context(), c"function f() {  var term = true;  try {    while(true) {      if (term) terminate();      term = false;    }    fail();  } catch(e) {    fail();  }}f()".p());
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    check!((*try_catch.exception().arrow()).is_null(), c"try_catch.Exception()->IsNull()");
    check!(try_catch.message().base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!try_catch.can_continue(), c"!try_catch.CanContinue()");
    check!(info.get_isolate().is_execution_terminating(), c"info.GetIsolate()->IsExecutionTerminating()");
}

pub unsafe fn do_loop_plain(p0: *const FunctionCallbackInfo<Value>) { do_loop(Ptr::new(p0)) }

pub unsafe fn fail(info: Ptr<FunctionCallbackInfo<Value>>) { unreachable!() }

pub unsafe fn fail_plain(p0: *const FunctionCallbackInfo<Value>) { fail(Ptr::new(p0)) }

pub unsafe fn loop_(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
    let result = compile_run_context(
        info.get_isolate().get_current_context(),
        c"try { doloop(); fail(); } catch(e) { fail(); }".p(),
    );
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(info.get_isolate().is_execution_terminating(), c"info.GetIsolate()->IsExecutionTerminating()");
}

pub unsafe fn loop_plain(p0: *const FunctionCallbackInfo<Value>) { loop_(Ptr::new(p0)) }

pub unsafe fn terminate_current_thread(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
    info.get_isolate().terminate_execution();
}

pub unsafe fn terminate_current_thread_plain(p0: *const FunctionCallbackInfo<Value>) {
    terminate_current_thread(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest {
    pub base: TestWithIsolate,
}

rt::derives!(ThreadTerminationTest, base: TestWithIsolate);

impl ThreadTerminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolate::construct_test_with_platform_with_isolate_mixin_no_counters(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(THREAD_TERMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolate::destroy_test_with_platform_with_isolate_mixin_no_counters(self); }

    #[inline]
    pub unsafe fn test_terminating_from_other_thread(&self, source: Ptr<i8>) {
        let p = rt::operator_new(size_of::<Semaphore>()).cast::<Semaphore>();
        p.construct(0);
        *SEMAPHORE.p().m() = p;
        rt::object!(thread = TerminatorThread::construct(self.i_isolate()));
        check!(thread.start(), c"thread.Start()");
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(self.isolate(), Some(signal_plain), Some(do_loop_plain));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        let result = self.try_run_js(source);
        check!(result.is_empty(), c"result.IsEmpty()");
        thread.join();
        let p_2 = *SEMAPHORE.p();
        if !p_2.is_null() {
            p_2.destroy();
            rt::operator_delete(p_2.cast::<rt::c_void>());
        }
        *SEMAPHORE.p().m() = Ptr::null();
    }

    #[inline]
    pub unsafe fn test_terminating_from_current_thread(&self, source: Ptr<i8>) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global =
            self.create_global_template(self.isolate(), Some(terminate_current_thread_plain), Some(do_loop_plain));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        let result = self.try_run_js(source);
        check!(result.is_empty(), c"result.IsEmpty()");
    }

    #[inline]
    pub unsafe fn create_global_template(
        &self,
        isolate: Ptr<Isolate>,
        terminate: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        doloop: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    ) -> Local<ObjectTemplate> {
        let global = ObjectTemplate::make(isolate, Local::new());
        global.set(
            Local::from_local(self.new_string(c"terminate".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                terminate,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global.set(
            Local::from_local(self.new_string(c"fail".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(fail_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global.set(
            Local::from_local(self.new_string(c"loop".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(loop_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global.set(
            Local::from_local(self.new_string(c"doloop".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                doloop,
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest),
    pub delete: unsafe fn(*mut ThreadTerminationTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTest),
    pub setup: unsafe fn(*mut ThreadTerminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_VTABLE: rt::Const<(rt::VTable<ThreadTerminationTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ThreadTerminationTestVtable {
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

pub unsafe fn do_loop_no_call(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::object!(try_catch = TryCatch::construct(info.get_isolate()));
    check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
    let result = compile_run_context(
        info.get_isolate().get_current_context(),
        c"var term = true;while(true) {  if (term) terminate();  term = false;}".p(),
    );
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    check!((*try_catch.exception().arrow()).is_null(), c"try_catch.Exception()->IsNull()");
    check!(try_catch.message().base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!try_catch.can_continue(), c"!try_catch.CanContinue()");
    check!(info.get_isolate().is_execution_terminating(), c"info.GetIsolate()->IsExecutionTerminating()");
}

pub unsafe fn do_loop_no_call_plain(p0: *const FunctionCallbackInfo<Value>) { do_loop_no_call(Ptr::new(p0)) }

/// Test that a single thread of JavaScript execution can terminate
/// itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global =
            self.create_global_template(self.isolate(), Some(terminate_current_thread_plain), Some(do_loop_plain));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        // Run a loop that will be infinite if thread termination does not work.
        let mut result = self.try_run_js(c"try { loop(); fail(); } catch(e) { fail(); }".p());
        check!(result.is_empty(), c"result.IsEmpty()");
        // Test that we can run the code again after thread termination.
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        result = self.try_run_js(c"try { loop(); fail(); } catch(e) { fail(); }".p());
        check!(result.is_empty(), c"result.IsEmpty()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateOnlyV8ThreadFromThreadItself".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 191)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 191), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 191), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest>(TestFactoryImpl::<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest>::new_thread_termination_test_terminate_only_v8_thread_from_thread_itself_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_TEST_VTABLE));
        // Test that a single thread of JavaScript execution can terminate
        // itself.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest),
    pub setup: unsafe fn(
        *mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTestVtable {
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

/// Test that a single thread of JavaScript execution can terminate
/// itself in a loop that performs no calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_no_call_plain),
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        // Run a loop that will be infinite if thread termination does not work.
        let mut result = self.try_run_js(*TEST_BODY_SOURCE.p());
        check!(result.is_empty(), c"result.IsEmpty()");
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        // Test that we can run the code again after thread termination.
        result = self.try_run_js(*TEST_BODY_SOURCE.p());
        check!(result.is_empty(), c"result.IsEmpty()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_only_v8_thread_from_thread_itself_no_loop_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateOnlyV8ThreadFromThreadItselfNoLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 210)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 210), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 210), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest>(TestFactoryImpl::<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest>::new_thread_termination_test_terminate_only_v8_thread_from_thread_itself_no_loop_test())).0).release().cast())
    };
}

/// Run a loop that will be infinite if thread termination does not work.
pub static TEST_BODY_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr()));

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_VTABLE
        ));
        // Test that a single thread of JavaScript execution can terminate
        // itself in a loop that performs no calls.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest),
    pub setup: unsafe fn(
        *mut ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTestVtable {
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

/// Test that a single thread of JavaScript execution can be terminated
/// from the side by another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest {
    pub unsafe fn test_body(&self) {
        // Run a loop that will be infinite if thread termination does not work.
        self.test_terminating_from_other_thread(c"try { loop(); fail(); } catch(e) { fail(); }".p());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_only_v8_thread_from_other_thread_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateOnlyV8ThreadFromOtherThread".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 229)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 229), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 229), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest>(TestFactoryImpl::<ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest>::new_thread_termination_test_terminate_only_v8_thread_from_other_thread_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_VTABLE));
        // Test that a single thread of JavaScript execution can be terminated
        // from the side by another thread.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest),
    pub setup: unsafe fn(
        *mut ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTestVtable {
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

/// Test that execution can be terminated from within JSON.stringify.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateJsonStringifyTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateJsonStringifyTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateJsonStringifyTest {
    pub unsafe fn test_body(&self) {
        self.test_terminating_from_current_thread(c"var x = [];x[2**31]=1;terminate();JSON.stringify(x);fail();".p());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_json_stringify_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateJsonStringify".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 236)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 236), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 236), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateJsonStringifyTest>(TestFactoryImpl::<ThreadTerminationTestTerminateJsonStringifyTest>::new_thread_termination_test_terminate_json_stringify_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateJsonStringifyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_VTABLE));
        // Test that execution can be terminated from within JSON.stringify.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateJsonStringifyTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateJsonStringifyTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateJsonStringifyTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateJsonStringifyTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateJsonStringifyTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateJsonStringifyTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateJsonStringifyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateJsonStringifyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateJsonStringifyTestVtable {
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
pub struct ThreadTerminationTestTerminateBigIntMultiplicationTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateBigIntMultiplicationTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateBigIntMultiplicationTest {
    pub unsafe fn test_body(&self) {
        self.test_terminating_from_current_thread(
            c"terminate();var a = 5n ** 555555n;var b = 3n ** 3333333n;a * b;fail();".p(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_multiplication_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateBigIntMultiplication".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 245)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 245), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 245), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateBigIntMultiplicationTest>(TestFactoryImpl::<ThreadTerminationTestTerminateBigIntMultiplicationTest>::new_thread_termination_test_terminate_bigint_multiplication_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateBigIntMultiplicationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntMultiplicationTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateBigIntMultiplicationTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateBigIntMultiplicationTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateBigIntMultiplicationTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateBigIntMultiplicationTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateBigIntMultiplicationTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestTerminateBigIntMultiplicationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateBigIntMultiplicationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntMultiplicationTestVtable {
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
pub struct ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        self.test_terminating_from_current_thread(c"function foo(a, b) { return a * b; }%PrepareFunctionForOptimization(foo);foo(1n, 2n);foo(1n, 2n);%OptimizeFunctionOnNextCall(foo);foo(1n, 2n);var a = 5n ** 555555n;var b = 3n ** 3333333n;terminate();foo(a, b);fail();".p());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_optimized_bigint_multiplication_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateOptimizedBigIntMultiplication".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 254)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 254), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 254), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest>(TestFactoryImpl::<ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest>::new_thread_termination_test_terminate_optimized_bigint_multiplication_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest),
    pub setup: unsafe fn(
        *mut ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTestVtable {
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
pub struct ThreadTerminationTestTerminateBigIntDivisionTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateBigIntDivisionTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateBigIntDivisionTest {
    pub unsafe fn test_body(&self) {
        self.test_terminating_from_current_thread(
            c"var a = 2n ** 2222222n;var b = 3n ** 333333n;terminate();a / b;fail();".p(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_division_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateBigIntDivision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 270)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 270), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 270), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateBigIntDivisionTest>(TestFactoryImpl::<ThreadTerminationTestTerminateBigIntDivisionTest>::new_thread_termination_test_terminate_bigint_division_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateBigIntDivisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntDivisionTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateBigIntDivisionTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateBigIntDivisionTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateBigIntDivisionTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateBigIntDivisionTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateBigIntDivisionTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateBigIntDivisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateBigIntDivisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntDivisionTestVtable {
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
pub struct ThreadTerminationTestTerminateOptimizedBigIntDivisionTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateOptimizedBigIntDivisionTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateOptimizedBigIntDivisionTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        self.test_terminating_from_current_thread(c"function foo(a, b) { return a / b; }%PrepareFunctionForOptimization(foo);foo(3n, 2n);foo(3n, 2n);%OptimizeFunctionOnNextCall(foo);foo(3n, 2n);var a = 2n ** 2222222n;var b = 3n ** 333333n;terminate();foo(a, b);fail();".p());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_optimized_bigint_division_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateOptimizedBigIntDivision".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 279)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 279), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateOptimizedBigIntDivisionTest>(TestFactoryImpl::<ThreadTerminationTestTerminateOptimizedBigIntDivisionTest>::new_thread_termination_test_terminate_optimized_bigint_division_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateOptimizedBigIntDivisionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOptimizedBigIntDivisionTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntDivisionTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntDivisionTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntDivisionTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntDivisionTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntDivisionTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestTerminateOptimizedBigIntDivisionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateOptimizedBigIntDivisionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateOptimizedBigIntDivisionTestVtable {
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
pub struct ThreadTerminationTestTerminateBigIntToStringTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateBigIntToStringTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateBigIntToStringTest {
    pub unsafe fn test_body(&self) {
        self.test_terminating_from_current_thread(c"var a = 2n ** 2222222n;terminate();a.toString();fail();".p());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_to_string_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateBigIntToString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 295)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 295), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 295), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateBigIntToStringTest>(TestFactoryImpl::<ThreadTerminationTestTerminateBigIntToStringTest>::new_thread_termination_test_terminate_bigint_to_string_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateBigIntToStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntToStringTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateBigIntToStringTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateBigIntToStringTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateBigIntToStringTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateBigIntToStringTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateBigIntToStringTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateBigIntToStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateBigIntToStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntToStringTestVtable {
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
pub struct ThreadTerminationTestTerminateBigIntFromStringTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateBigIntFromStringTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateBigIntFromStringTest {
    pub unsafe fn test_body(&self) {
        self.test_terminating_from_current_thread(
            c"var a = '12344567890'.repeat(100000);\nterminate();\nBigInt(a);\nfail();\n".p(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_from_string_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateBigIntFromString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 303), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateBigIntFromStringTest>(TestFactoryImpl::<ThreadTerminationTestTerminateBigIntFromStringTest>::new_thread_termination_test_terminate_bigint_from_string_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateBigIntFromStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntFromStringTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateBigIntFromStringTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateBigIntFromStringTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateBigIntFromStringTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateBigIntFromStringTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateBigIntFromStringTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateBigIntFromStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateBigIntFromStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntFromStringTestVtable {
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
pub struct ThreadTerminationTestTerminateGetBigIntDescriptionTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateGetBigIntDescriptionTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateGetBigIntDescriptionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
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
        rt::object!(context_scope = ContextScope::construct(context));
        let mut val = self.run_js(c"1n << (64n * 20000n)".p());
        check!(val.is_bigint(), c"val->IsBigInt()");
        let mut bigint = val.as_bigint();
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        self.isolate().terminate_execution();
        let mut desc = get_bigint_description(self.isolate(), bigint);
        check!(!desc.base.is_empty(), c"!desc.IsEmpty()");
        check_gt!(desc.length(), 0, c"desc->Length() > 0");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        // Subsequent JS execution must be terminated, proving termination was
        // preserved.
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            let res = self.try_run_js(c"1 + 1".p());
            check!(res.is_empty(), c"res.IsEmpty()");
            check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        }
        // Cancel termination for cleanup and value verification.
        self.isolate().cancel_terminate_execution();
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        // Verify that the description matches the BigInt value.
        context
            .global()
            .set(context, Local::from_local(self.new_string(c"bigint".p())), Local::from_local_bigint(bigint))
            .check();
        context.global().set(context, Local::from_local(self.new_string(c"desc".p())), Local::from_local(desc)).check();
        let mut check = self.run_js(c"desc === '0x' + bigint.toString(16) + 'n'".p());
        check!(check.is_true(), c"check->IsTrue()");
        let mut parsed = self.run_js(c"BigInt(desc.slice(0, -1)) === bigint".p());
        check!(parsed.is_true(), c"parsed->IsTrue()");
        val = self.run_js(c"-(1n << (64n * 20000n))".p());
        check!(val.is_bigint(), c"val->IsBigInt()");
        bigint = val.as_bigint();
        self.isolate().terminate_execution();
        desc = get_bigint_description(self.isolate(), bigint);
        check!(!desc.base.is_empty(), c"!desc.IsEmpty()");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        self.isolate().cancel_terminate_execution();
        context
            .global()
            .set(context, Local::from_local(self.new_string(c"bigint".p())), Local::from_local_bigint(bigint))
            .check();
        context.global().set(context, Local::from_local(self.new_string(c"desc".p())), Local::from_local(desc)).check();
        check = self.run_js(c"desc === '-0x' + (-bigint).toString(16) + 'n'".p());
        check!(check.is_true(), c"check->IsTrue()");
        parsed = self.run_js(c"-BigInt(desc.slice(1, -1)) === bigint".p());
        check!(parsed.is_true(), c"parsed->IsTrue()");
        // When an external TryCatch is active during an interrupted
        // get_bigint_description call, it should not be left in a terminated state,
        // while subsequent JS execution should still terminate.
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        self.isolate().terminate_execution();
        desc = get_bigint_description(self.isolate(), bigint);
        check!(!desc.base.is_empty(), c"!desc.IsEmpty()");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        check!(!try_catch.has_terminated(), c"!try_catch.HasTerminated()");
        check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
        check!(try_catch.can_continue(), c"try_catch.CanContinue()");
        let res = self.try_run_js(c"1 + 1".p());
        check!(res.is_empty(), c"res.IsEmpty()");
        check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        try_catch.reset();
        self.isolate().cancel_terminate_execution();
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_get_bigint_description_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateGetBigIntDescription".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 311), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateGetBigIntDescriptionTest>(TestFactoryImpl::<ThreadTerminationTestTerminateGetBigIntDescriptionTest>::new_thread_termination_test_terminate_get_bigint_description_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateGetBigIntDescriptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateGetBigIntDescriptionTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntDescriptionTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntDescriptionTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntDescriptionTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntDescriptionTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntDescriptionTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntDescriptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateGetBigIntDescriptionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateGetBigIntDescriptionTestVtable {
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
pub struct ThreadTerminationTestTerminateGetBigIntStringValueTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateGetBigIntStringValueTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateGetBigIntStringValueTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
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
        rt::object!(context_scope = ContextScope::construct(context));
        let mut val = self.run_js(c"1n << (64n * 20000n)".p());
        check!(val.is_bigint(), c"val->IsBigInt()");
        let mut bigint = val.as_bigint();
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        self.isolate().terminate_execution();
        let mut str_ = get_bigint_string_value(self.isolate(), bigint);
        check!(!str_.base.is_empty(), c"!str.IsEmpty()");
        check_gt!(str_.length(), 0, c"str->Length() > 0");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        // Subsequent JS execution must be terminated, proving termination was
        // preserved.
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            let res = self.try_run_js(c"1 + 1".p());
            check!(res.is_empty(), c"res.IsEmpty()");
            check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        }
        // Cancel termination for cleanup and value verification.
        self.isolate().cancel_terminate_execution();
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        // Verify that the string value matches the BigInt value.
        context
            .global()
            .set(context, Local::from_local(self.new_string(c"bigint".p())), Local::from_local_bigint(bigint))
            .check();
        context.global().set(context, Local::from_local(self.new_string(c"str".p())), Local::from_local(str_)).check();
        let mut check = self.run_js(c"str === '0x' + bigint.toString(16)".p());
        check!(check.is_true(), c"check->IsTrue()");
        let mut parsed = self.run_js(c"BigInt(str) === bigint".p());
        check!(parsed.is_true(), c"parsed->IsTrue()");
        val = self.run_js(c"-(1n << (64n * 20000n))".p());
        check!(val.is_bigint(), c"val->IsBigInt()");
        bigint = val.as_bigint();
        self.isolate().terminate_execution();
        str_ = get_bigint_string_value(self.isolate(), bigint);
        check!(!str_.base.is_empty(), c"!str.IsEmpty()");
        check!(!self.i_isolate().has_exception(), c"!i_isolate()->has_exception()");
        self.isolate().cancel_terminate_execution();
        context
            .global()
            .set(context, Local::from_local(self.new_string(c"bigint".p())), Local::from_local_bigint(bigint))
            .check();
        context.global().set(context, Local::from_local(self.new_string(c"str".p())), Local::from_local(str_)).check();
        check = self.run_js(c"str === '-0x' + (-bigint).toString(16)".p());
        check!(check.is_true(), c"check->IsTrue()");
        parsed = self.run_js(c"-BigInt(str.slice(1)) === bigint".p());
        check!(parsed.is_true(), c"parsed->IsTrue()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_get_bigint_string_value_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateGetBigIntStringValue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 386)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 386), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 386), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateGetBigIntStringValueTest>(TestFactoryImpl::<ThreadTerminationTestTerminateGetBigIntStringValueTest>::new_thread_termination_test_terminate_get_bigint_string_value_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateGetBigIntStringValueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateGetBigIntStringValueTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntStringValueTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntStringValueTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntStringValueTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntStringValueTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntStringValueTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestTerminateGetBigIntStringValueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateGetBigIntStringValueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateGetBigIntStringValueTestVtable {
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

pub unsafe fn loop_get_property(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::object!(try_catch = TryCatch::construct(info.get_isolate()));
    check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
    // trigger stack check.
    let result = compile_run_context(info.get_isolate().get_current_context(), c"function f() {  try {    while(true) {      terminate_or_return_object().x;    }    fail();  } catch(e) {    (function() {})();    fail();  }}f()".p());
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    check!((*try_catch.exception().arrow()).is_null(), c"try_catch.Exception()->IsNull()");
    check!(try_catch.message().base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!try_catch.can_continue(), c"!try_catch.CanContinue()");
    check!(info.get_isolate().is_execution_terminating(), c"info.GetIsolate()->IsExecutionTerminating()");
}

pub unsafe fn loop_get_property_plain(p0: *const FunctionCallbackInfo<Value>) { loop_get_property(Ptr::new(p0)) }

pub static CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn terminate_or_return_object(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    *CALL_COUNT.p().m() = (*CALL_COUNT.p()).wrapping_add(1);
    if *CALL_COUNT.p() == 10 {
        check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
        info.get_isolate().terminate_execution();
        return;
    }
    let result = Object::make(info.get_isolate());
    let context = info.get_isolate().get_current_context();
    let val = result.set(
        context,
        Local::from_local(
            Ptr::to(&mut String::new_from_utf8(info.get_isolate(), c"x".p(), NewStringType::Normal, -1))
                .to_local_checked(),
        ),
        Local::from_local_integer(Integer::make(info.get_isolate(), 42)),
    );
    check!(val.from_just(), c"val.FromJust()");
    Ptr::to(&mut info.get_return_value()).set_local(result);
}

pub unsafe fn terminate_or_return_object_plain(p0: *const FunctionCallbackInfo<Value>) {
    terminate_or_return_object(Ptr::new(p0))
}

/// Test that we correctly handle termination exceptions if they are
/// triggered by the creation of error objects in connection with ICs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateLoadICExceptionTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateLoadICExceptionTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateLoadICExceptionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = ObjectTemplate::make(self.isolate(), Local::new());
        global.set(
            Local::from_local(self.new_string(c"terminate_or_return_object".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(terminate_or_return_object_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global.set(
            Local::from_local(self.new_string(c"fail".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(fail_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        global.set(
            Local::from_local(self.new_string(c"loop".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(loop_get_property_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        // Run a loop that will be infinite if thread termination does not work.
        *CALL_COUNT.p().m() = 0;
        let mut result = compile_run_context(
            self.isolate().get_current_context(),
            *THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_BODY_SOURCE.p(),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
        // Test that we can run the code again after thread termination.
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        *CALL_COUNT.p().m() = 0;
        result = compile_run_context(
            self.isolate().get_current_context(),
            *THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_BODY_SOURCE.p(),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_load_ic_exception_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateLoadICException".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 487)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 487), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 487), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateLoadICExceptionTest>(TestFactoryImpl::<ThreadTerminationTestTerminateLoadICExceptionTest>::new_thread_termination_test_terminate_load_ic_exception_test())).0).release().cast())
    };
}

/// Run a loop that will be infinite if thread termination does not work.
pub static THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_BODY_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr()));

impl ThreadTerminationTestTerminateLoadICExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_VTABLE));
        // Test that we correctly handle termination exceptions if they are
        // triggered by the creation of error objects in connection with ICs.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateLoadICExceptionTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateLoadICExceptionTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateLoadICExceptionTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateLoadICExceptionTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateLoadICExceptionTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateLoadICExceptionTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateLoadICExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateLoadICExceptionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateLoadICExceptionTestVtable {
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

pub static REENTER_SCRIPT_1: rt::Global<Persistent<String>> = rt::Global::zeroed();

pub unsafe fn start_reenter_script_1() {
    rt::at_exit!(REENTER_SCRIPT_1.p());
}

pub static REENTER_SCRIPT_2: rt::Global<Persistent<String>> = rt::Global::zeroed();

pub unsafe fn start_reenter_script_2() {
    rt::at_exit!(REENTER_SCRIPT_2.p());
}

pub unsafe fn do_loop_cancel_terminate(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    rt::object!(try_catch = TryCatch::construct(isolate));
    check!(!isolate.is_execution_terminating(), c"!isolate->IsExecutionTerminating()");
    let result = compile_run_context(
        isolate.get_current_context(),
        c"var term = true;while(true) {  if (term) terminate();  term = false;}fail();".p(),
    );
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    check!((*try_catch.exception().arrow()).is_null(), c"try_catch.Exception()->IsNull()");
    check!(try_catch.message().base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!try_catch.can_continue(), c"!try_catch.CanContinue()");
    check!(isolate.is_execution_terminating(), c"isolate->IsExecutionTerminating()");
    check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
    isolate.cancel_terminate_execution();
    check!(!isolate.is_execution_terminating(), c"!isolate->IsExecutionTerminating()");
}

pub unsafe fn do_loop_cancel_terminate_plain(p0: *const FunctionCallbackInfo<Value>) {
    do_loop_cancel_terminate(Ptr::new(p0))
}

/// Test that a single thread of JavaScript execution can terminate
/// itself and then resume execution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_cancel_terminate_plain),
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        // Check that execution completed with correct return value.
        let result = Ptr::to(&mut compile_run_context(
            self.isolate().get_current_context(),
            c"try { doloop(); } catch(e) { fail(); } 'completed';".p(),
        ))
        .to_local_checked();
        check!(
            Ptr::to(
                &mut result
                    .equals(self.isolate().get_current_context(), Local::from_local(self.new_string(c"completed".p())))
            )
            .from_just_move(),
            c"result->Equals(isolate()->GetCurrentContext(), NewString(\"completed\")) .FromJust()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_cancel_terminate_from_thread_itself_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateCancelTerminateFromThreadItself".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 539)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 539), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 539), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest>(TestFactoryImpl::<ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest>::new_thread_termination_test_terminate_cancel_terminate_from_thread_itself_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_VTABLE));
        // Test that a single thread of JavaScript execution can terminate
        // itself and then resume execution.
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest),
    pub setup: unsafe fn(
        *mut ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTestVtable {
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

pub unsafe fn microtask_should_not_run(info: Ptr<FunctionCallbackInfo<Value>>) { unreachable!() }

pub unsafe fn microtask_should_not_run_plain(p0: *const FunctionCallbackInfo<Value>) {
    microtask_should_not_run(Ptr::new(p0))
}

pub unsafe fn microtask_loop_forever(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Enqueue another should-not-run task to ensure we clean out the queue
    // when we terminate.
    isolate.get_current_context().get_microtask_queue().cast::<MicrotaskQueue>().enqueue_microtask_isolate(
        isolate,
        Ptr::to(&mut Function::make(
            isolate.get_current_context(),
            Some(microtask_should_not_run_plain),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked(),
    );
    compile_run_context(isolate.get_current_context(), c"terminate(); while (true) { }".p());
    check!(isolate.is_execution_terminating(), c"isolate->IsExecutionTerminating()");
}

pub unsafe fn microtask_loop_forever_plain(p0: *const FunctionCallbackInfo<Value>) {
    microtask_loop_forever(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest {
    pub unsafe fn test_body(&self) {
        let p = rt::operator_new(size_of::<Semaphore>()).cast::<Semaphore>();
        p.construct(0);
        *SEMAPHORE.p().m() = p;
        rt::object!(thread = TerminatorThread::construct(self.i_isolate()));
        check!(thread.start(), c"thread.Start()");
        self.isolate().set_microtasks_policy(MicrotasksPolicy::Explicit);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(self.isolate(), Some(signal_plain), Some(do_loop_plain));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let microtask_queue = context.get_microtask_queue();
        microtask_queue.cast::<MicrotaskQueue>().enqueue_microtask_isolate(
            self.isolate(),
            Ptr::to(&mut Function::make(
                context,
                Some(microtask_loop_forever_plain),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ))
            .to_local_checked(),
        );
        // The second task should never be run because we bail out if we're
        // terminating.
        microtask_queue.cast::<MicrotaskQueue>().enqueue_microtask_isolate(
            self.isolate(),
            Ptr::to(&mut Function::make(
                context,
                Some(microtask_should_not_run_plain),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            ))
            .to_local_checked(),
        );
        self.isolate().perform_microtask_checkpoint();
        self.isolate().cancel_terminate_execution();
        // Should not run microtask_should_not_run.
        self.isolate().perform_microtask_checkpoint();
        thread.join();
        let p_2 = *SEMAPHORE.p();
        if !p_2.is_null() {
            p_2.destroy();
            rt::operator_delete(p_2.cast::<rt::c_void>());
        }
        *SEMAPHORE.p().m() = Ptr::null();
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_from_other_thread_while_microtask_running_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateFromOtherThreadWhileMicrotaskRunning".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 573)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 573), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 573), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest>(TestFactoryImpl::<ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest>::new_thread_termination_test_terminate_from_other_thread_while_microtask_running_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest),
    pub setup: unsafe fn(
        *mut ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTestVtable {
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

pub static CALLBACK_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn counter_callback(isolate: Ptr<Isolate>, data: Ptr<rt::c_void>) {
    *CALLBACK_COUNTER.p().m() = (*CALLBACK_COUNTER.p()).wrapping_add(1);
}

pub unsafe fn counter_callback_plain(p0: *mut Isolate, p1: *mut rt::c_void) {
    counter_callback(Ptr::new(p0), Ptr::new(p1))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestPostponeTerminateExceptionTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestPostponeTerminateExceptionTest, base: ThreadTerminationTest);

impl ThreadTerminationTestPostponeTerminateExceptionTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global =
            self.create_global_template(self.isolate(), Some(terminate_current_thread_plain), Some(do_loop_plain));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        {
            // Postpone terminate execution interrupts.
            rt::object!(p1 = PostponeInterruptsScope::construct(self.i_isolate(), StackGuard::TERMINATE_EXECUTION));
            // API interrupts should still be triggered.
            self.isolate().request_interrupt(Some(counter_callback_plain), Ptr::null());
            check_eq!(0, *CALLBACK_COUNTER.p(), c"0 == callback_counter");
            self.run_js(*TERMINATE_AND_LOOP.p());
            check!(!try_catch.has_terminated(), c"!try_catch.HasTerminated()");
            check_eq!(1, *CALLBACK_COUNTER.p(), c"1 == callback_counter");
            {
                // Postpone API interrupts as well.
                rt::object!(p2 = PostponeInterruptsScope::construct(self.i_isolate(), StackGuard::API_INTERRUPT));
                // None of the two interrupts should trigger.
                self.isolate().request_interrupt(Some(counter_callback_plain), Ptr::null());
                self.run_js(*TERMINATE_AND_LOOP.p());
                check!(!try_catch.has_terminated(), c"!try_catch.HasTerminated()");
                check_eq!(1, *CALLBACK_COUNTER.p(), c"1 == callback_counter");
            }
            // Now the previously requested API interrupt should trigger.
            self.run_js(*TERMINATE_AND_LOOP.p());
            check!(!try_catch.has_terminated(), c"!try_catch.HasTerminated()");
            check_eq!(2, *CALLBACK_COUNTER.p(), c"2 == callback_counter");
        }
        // Now the previously requested terminate execution interrupt should trigger.
        self.try_run_js(c"for (var i = 0; i < 10000; i++);".p());
        check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
        check_eq!(2, *CALLBACK_COUNTER.p(), c"2 == callback_counter");
    }
}

pub static THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_postpone_terminate_exception_test_test_info() {
    *THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"PostponeTerminateException".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 609)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 609), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 609), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestPostponeTerminateExceptionTest>(TestFactoryImpl::<ThreadTerminationTestPostponeTerminateExceptionTest>::new_thread_termination_test_postpone_terminate_exception_test())).0).release().cast())
    };
}

pub static TERMINATE_AND_LOOP: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"terminate(); for (var i = 0; i < 10000; i++);".as_ptr()));

impl ThreadTerminationTestPostponeTerminateExceptionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestPostponeTerminateExceptionTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestPostponeTerminateExceptionTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestPostponeTerminateExceptionTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestPostponeTerminateExceptionTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestPostponeTerminateExceptionTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestPostponeTerminateExceptionTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestPostponeTerminateExceptionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestPostponeTerminateExceptionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestPostponeTerminateExceptionTestVtable {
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

pub unsafe fn assert_finished_code_run(isolate: Ptr<Isolate>) {
    rt::object!(try_catch = TryCatch::construct(isolate));
    compile_run_context(isolate.get_current_context(), c"for (var i = 0; i < 10000; i++);".p());
    check!(!try_catch.has_terminated(), c"!try_catch.HasTerminated()");
}

pub unsafe fn request_termiante_and_call_api(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    info.get_isolate().terminate_execution();
    assert_finished_code_run(info.get_isolate());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestErrorObjectAfterTerminationTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestErrorObjectAfterTerminationTest, base: ThreadTerminationTest);

impl ThreadTerminationTestErrorObjectAfterTerminationTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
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
        rt::object!(context_scope = ContextScope::construct(context));
        self.isolate().terminate_execution();
        let error = Exception::error(self.new_string(c"error".p()), Local::new());
        check!(error.is_native_error(), c"error->IsNativeError()");
    }
}

pub static THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_error_object_after_termination_test_test_info() {
    *THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"ErrorObjectAfterTermination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 665)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 665), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 665), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestErrorObjectAfterTerminationTest>(TestFactoryImpl::<ThreadTerminationTestErrorObjectAfterTerminationTest>::new_thread_termination_test_error_object_after_termination_test())).0).release().cast())
    };
}

impl ThreadTerminationTestErrorObjectAfterTerminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestErrorObjectAfterTerminationTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestErrorObjectAfterTerminationTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestErrorObjectAfterTerminationTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestErrorObjectAfterTerminationTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestErrorObjectAfterTerminationTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestErrorObjectAfterTerminationTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestErrorObjectAfterTerminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestErrorObjectAfterTerminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestErrorObjectAfterTerminationTestVtable {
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

pub unsafe fn inner_try_call_terminate(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(!info.get_isolate().is_execution_terminating(), c"!info.GetIsolate()->IsExecutionTerminating()");
    let isolate = info.get_isolate();
    let global = isolate.get_current_context().global();
    let loop_ = Local::<Function>::cast(
        Ptr::to(&mut global.get(
            isolate.get_current_context(),
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(isolate, c"loop".p(), NewStringType::Normal, -1)).to_local_checked(),
            ),
        ))
        .to_local_checked(),
    );
    let mut exception = MaybeDirectHandle::<objects::Object>::new();
    let result = Execution::try_call(
        isolate.cast(),
        DirectHandle::from_direct_handle_js_receiver(Utils::open_direct_handle_function(loop_.deref())),
        DirectHandle::from_direct_handle_js_receiver(Utils::open_direct_handle_object(global.deref())),
        Vector::new(),
        MessageHandling::Report,
        exception.p(),
    );
    check!(result.is_null(), c"result.is_null()");
    check!(exception.is_null(), c"exception.is_null()");
    // try_call reschedules the termination exception.
    check!(info.get_isolate().is_execution_terminating(), c"info.GetIsolate()->IsExecutionTerminating()");
}

pub unsafe fn inner_try_call_terminate_plain(p0: *const FunctionCallbackInfo<Value>) {
    inner_try_call_terminate(Ptr::new(p0))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminationInInnerTryCallTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminationInInnerTryCallTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminationInInnerTryCallTest {
    pub unsafe fn test_body(&self) {
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global_template = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_no_call_plain),
        );
        global_template.set(
            Local::from_local(self.new_string(c"inner_try_call_terminate".p())),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                self.isolate(),
                Some(inner_try_call_terminate_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            self.try_run_js(c"inner_try_call_terminate()".p());
            check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
            // Any further exectutions in this TryCatch scope would fail.
            check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
        }
        // Leaving the TryCatch cleared the termination exception.
        let result = self.run_js(c"2 + 2".p()).int32_value(self.isolate().get_current_context());
        check_eq!(4, result.from_just(), c"4 == result.FromJust()");
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_termination_in_inner_try_call_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminationInInnerTryCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 695)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 695), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 695), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminationInInnerTryCallTest>(TestFactoryImpl::<ThreadTerminationTestTerminationInInnerTryCallTest>::new_thread_termination_test_termination_in_inner_try_call_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminationInInnerTryCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminationInInnerTryCallTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminationInInnerTryCallTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminationInInnerTryCallTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminationInInnerTryCallTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminationInInnerTryCallTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminationInInnerTryCallTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminationInInnerTryCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminationInInnerTryCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminationInInnerTryCallTestVtable {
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
pub struct ThreadTerminationTestTerminateAndTryCallTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateAndTryCallTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateAndTryCallTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_cancel_terminate_plain),
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
            // Terminate execution has been triggered inside try_call, but re-requested
            // to trigger later.
            check!(
                self.try_run_js(c"terminate(); reference_error();".p()).is_empty(),
                c"TryRunJS(\"terminate(); reference_error();\").IsEmpty()"
            );
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
            let value = Ptr::to(
                &mut context
                    .global()
                    .get(self.isolate().get_current_context(), Local::from_local(self.new_string(c"terminate".p()))),
            )
            .to_local_checked();
            check!(value.is_function(), c"value->IsFunction()");
            // Any further executions in this TryCatch scope fail.
            check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
            check!(self.try_run_js(c"1 + 1".p()).is_empty(), c"TryRunJS(\"1 + 1\").IsEmpty()");
            check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
        }
        // Leaving the TryCatch cleared the termination exception.
        let result = self.run_js(c"2 + 2".p()).int32_value(self.isolate().get_current_context());
        check_eq!(4, result.from_just(), c"4 == result.FromJust()");
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_and_try_call_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateAndTryCall".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 717)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 717), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 717), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateAndTryCallTest>(TestFactoryImpl::<ThreadTerminationTestTerminateAndTryCallTest>::new_thread_termination_test_terminate_and_try_call_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateAndTryCallTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateAndTryCallTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateAndTryCallTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateAndTryCallTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateAndTryCallTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateAndTryCallTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateAndTryCallTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateAndTryCallTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateAndTryCallTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateAndTryCallTestVtable {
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
pub struct ConsoleImpl {
    pub base: ConsoleDelegate,
}

rt::derives!(ConsoleImpl, base: ConsoleDelegate);

impl ConsoleImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ConsoleDelegate::new() };
        this.vptr = Ptr::new(rt::table!(CONSOLE_IMPL_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<ConsoleImplVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { ConsoleDelegate::destroy(self); }
}

rt::forward!(ConsoleImpl as New: new() -> Self = Self::new);

impl ConsoleImpl {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}

    #[inline]
    pub unsafe fn log(&self, info: Ptr<ConsoleCallArguments>, p2: Ptr<ConsoleContext>) {
        compile_run_context(Isolate::get_current().get_current_context(), c"1 + 1".p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleImplVtable {
    pub trace: unsafe fn(*const ConsoleImpl, *mut Visitor),
    pub debug: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub error: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub info: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub log: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub warn: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub dir_xml: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub table: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub trace_2: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub group: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_collapsed: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub group_end: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub clear: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub count: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub count_reset: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub assert_: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub profile_end: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub time: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_log: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_end: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub time_stamp: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut ConsoleImpl),
    pub delete: unsafe fn(*mut ConsoleImpl),
}

pub static CONSOLE_IMPL_VTABLE: rt::Const<(rt::VTable<ConsoleImplVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ConsoleImplVtable {
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
        debug: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).debug(Ptr::new(p1), Ptr::new(p2)) },
        error: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).error(Ptr::new(p1), Ptr::new(p2)) },
        info: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).info(Ptr::new(p1), Ptr::new(p2)) },
        log: |p0, p1, p2| unsafe { (*p0).log(Ptr::new(p1), Ptr::new(p2)) },
        warn: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).warn(Ptr::new(p1), Ptr::new(p2)) },
        dir: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).dir(Ptr::new(p1), Ptr::new(p2)) },
        dir_xml: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).dir_xml(Ptr::new(p1), Ptr::new(p2)) },
        table: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).table(Ptr::new(p1), Ptr::new(p2)) },
        trace_2: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ConsoleDelegate).trace_console_call_arguments(Ptr::new(p1), Ptr::new(p2))
        },
        group: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).group(Ptr::new(p1), Ptr::new(p2)) },
        group_collapsed: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ConsoleDelegate).group_collapsed(Ptr::new(p1), Ptr::new(p2))
        },
        group_end: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).group_end(Ptr::new(p1), Ptr::new(p2)) },
        clear: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).clear(Ptr::new(p1), Ptr::new(p2)) },
        count: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).count(Ptr::new(p1), Ptr::new(p2)) },
        count_reset: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ConsoleDelegate).count_reset(Ptr::new(p1), Ptr::new(p2))
        },
        assert_: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).assert(Ptr::new(p1), Ptr::new(p2)) },
        profile: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).profile(Ptr::new(p1), Ptr::new(p2)) },
        profile_end: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut ConsoleDelegate).profile_end(Ptr::new(p1), Ptr::new(p2))
        },
        time: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).time(Ptr::new(p1), Ptr::new(p2)) },
        time_log: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).time_log(Ptr::new(p1), Ptr::new(p2)) },
        time_end: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).time_end(Ptr::new(p1), Ptr::new(p2)) },
        time_stamp: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut ConsoleDelegate).time_stamp(Ptr::new(p1), Ptr::new(p2)) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<ConsoleImpl>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

rt::forward!(ConsoleImpl as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateConsoleTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateConsoleTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateConsoleTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let console_impl = make_garbage_collected::<ConsoleImpl>(self.isolate().get_cpp_heap().get_allocation_handle());
        set_console_delegate(self.isolate(), console_impl.cast());
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_cancel_terminate_plain),
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // setup console global.
            let _inner_scope = rt::scoped(HandleScope::new(self.isolate()));
            let name = String::new_from_utf8_literal_with_type::<8, 8>(
                self.isolate(),
                Ptr::new(rt::literal(b"console\0")),
                NewStringType::Internalized,
            );
            let console = Ptr::to(&mut context.get_extras_binding_object().get(context, Local::from_local(name)))
                .to_local_checked();
            Ptr::to(&mut context.global().set(context, Local::from_local(name), console)).from_just_move();
        }
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        check!(
            self.try_run_js(c"terminate(); console.log(); fail();".p()).is_empty(),
            c"TryRunJS(\"terminate(); console.log(); fail();\").IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_console_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateConsole".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 764)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 764), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 764), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateConsoleTest>(TestFactoryImpl::<ThreadTerminationTestTerminateConsoleTest>::new_thread_termination_test_terminate_console_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateConsoleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateConsoleTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateConsoleTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateConsoleTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateConsoleTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateConsoleTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateConsoleTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateConsoleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateConsoleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateConsoleTestVtable {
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
pub struct ThreadTerminationTestTerminationClearArrayJoinStackTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminationClearArrayJoinStackTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminationClearArrayJoinStackTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global_template = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_no_call_plain),
        );
        {
            let context = Context::make(
                self.isolate(),
                Ptr::null(),
                MaybeLocal::from_local(global_template),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            {
                rt::object!(try_catch = TryCatch::construct(self.isolate()));
                self.try_run_js(c"var error = false;var a = [{toString(){if(error)loop()}}];function Join(){ return a.join();}; %PrepareFunctionForOptimization(Join);Join();%OptimizeFunctionOnNextCall(Join);error = true;Join();".p());
                check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
                check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
            }
            expect_that_5!(
                Ptr::to(&mut self.run_js(c"a[0] = 1; Join();".p())),
                is_string(c"1".p()),
                Local<Value>,
                c"RunJS(\"a[0] = 1; Join();\")",
                c"../../test/unittests/execution/thread-termination-unittest.cc",
                814
            );
        }
        {
            let context = Context::make(
                self.isolate(),
                Ptr::null(),
                MaybeLocal::from_local(global_template),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            {
                rt::object!(try_catch = TryCatch::construct(self.isolate()));
                self.try_run_js(c"var a = [{toString(){loop()}}];function Join(){ return a.join();}; Join();".p());
                check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
                check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
            }
            expect_that_5!(
                Ptr::to(&mut self.run_js(c"a[0] = 1; Join();".p())),
                is_string(c"1".p()),
                Local<Value>,
                c"RunJS(\"a[0] = 1; Join();\")",
                c"../../test/unittests/execution/thread-termination-unittest.cc",
                828
            );
        }
        let console_impl = make_garbage_collected::<ConsoleImpl>(self.isolate().get_cpp_heap().get_allocation_handle());
        set_console_delegate(self.isolate(), console_impl.cast());
        let _middle_scope = rt::scoped(HandleScope::new(self.isolate()));
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global_template),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // setup console global.
            let _inner_scope = rt::scoped(HandleScope::new(self.isolate()));
            let name = String::new_from_utf8_literal_with_type::<8, 8>(
                self.isolate(),
                Ptr::new(rt::literal(b"console\0")),
                NewStringType::Internalized,
            );
            let console = Ptr::to(&mut context.get_extras_binding_object().get(context, Local::from_local(name)))
                .to_local_checked();
            Ptr::to(&mut context.global().set(context, Local::from_local(name), console)).from_just_move();
        }
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
            check!(self.try_run_js(c"var a = [{toString(){terminate();console.log();fail()}}];function Join() {return a.join();}Join();".p()).is_empty(), c"TryRunJS(\"var a = [{toString(){terminate();console.log();fail()}}];\" \"function Join() {return a.join();}\" \"Join();\") .IsEmpty()");
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
        }
        expect_that_5!(
            Ptr::to(&mut self.run_js(c"a[0] = 1; Join();".p())),
            is_string(c"1".p()),
            Local<Value>,
            c"RunJS(\"a[0] = 1; Join();\")",
            c"../../test/unittests/execution/thread-termination-unittest.cc",
            858
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_termination_clear_array_join_stack_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminationClearArrayJoinStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 792)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 792), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 792), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminationClearArrayJoinStackTest>(TestFactoryImpl::<ThreadTerminationTestTerminationClearArrayJoinStackTest>::new_thread_termination_test_termination_clear_array_join_stack_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminationClearArrayJoinStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminationClearArrayJoinStackTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminationClearArrayJoinStackTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminationClearArrayJoinStackTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminationClearArrayJoinStackTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminationClearArrayJoinStackTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminationClearArrayJoinStackTest),
    pub setup:
        unsafe fn(*mut ThreadTerminationTestTerminationClearArrayJoinStackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminationClearArrayJoinStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminationClearArrayJoinStackTestVtable {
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
pub struct TerminatorSleeperThread {
    pub base: Thread,
    pub isolate: Ptr<Isolate>,
    pub sleep_ms: i32,
}

rt::derives!(TerminatorSleeperThread, base: Thread);

impl TerminatorSleeperThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, sleep_ms: i32) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"TerminatorSlepperThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TERMINATOR_SLEEPER_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().sleep_ms = sleep_ms;
    }

    #[inline]
    pub unsafe fn run(&self) {
        OS::sleep(TimeDelta::from_milliseconds(self.sleep_ms as isize));
        self.isolate.terminate_execution();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorSleeperThreadVtable {
    pub destroy: unsafe fn(*mut TerminatorSleeperThread),
    pub delete: unsafe fn(*mut TerminatorSleeperThread),
    pub run: unsafe fn(*mut TerminatorSleeperThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TerminatorSleeperThread),
    pub dispatch: unsafe fn(*mut TerminatorSleeperThread),
}

impl rt::Destroy for TerminatorSleeperThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TerminatorSleeperThread) { TerminatorSleeperThread::destroy(&*this) }
}

pub static TERMINATOR_SLEEPER_THREAD_VTABLE: rt::Const<(rt::VTable<TerminatorSleeperThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TerminatorSleeperThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateRegExpTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateRegExpTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateRegExpTest {
    pub unsafe fn test_body(&self) {
        V8_FLAGS.allow_natives_syntax.set(true);
        // We want to be stuck regexp execution, so no fallback to linear-time
        // engine.
        // TODO(mbid,v8:10765): Find a way to test interrupt support of the
        // experimental engine.
        V8_FLAGS.enable_experimental_regexp_engine_on_excessive_backtracks.set(false);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_cancel_terminate_plain),
        );
        let context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        rt::object!(try_catch = TryCatch::construct(self.isolate()));
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        check!(
            !self.run_js(c"var re = /(x+)+y$/; re.test('x');".p()).base.is_empty(),
            c"!RunJS(\"var re = /(x+)+y$/; re.test('x');\").IsEmpty()"
        );
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
        rt::object!(terminator = TerminatorSleeperThread::construct(self.isolate(), 100));
        check!(terminator.start(), c"terminator.Start()");
        check!(
            self.try_run_js(c"re.test('xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'); fail();".p()).is_empty(),
            c"TryRunJS(\"re.test('xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'); fail();\") .IsEmpty()"
        );
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
        check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_regexp_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateRegExp".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 878)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 878), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 878), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateRegExpTest>(TestFactoryImpl::<ThreadTerminationTestTerminateRegExpTest>::new_thread_termination_test_terminate_regexp_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateRegExpTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateRegExpTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateRegExpTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateRegExpTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateRegExpTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateRegExpTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateRegExpTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateRegExpTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateRegExpTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateRegExpTestVtable {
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
pub struct ThreadTerminationTestTerminateInMicrotaskTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateInMicrotaskTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateInMicrotaskTest {
    pub unsafe fn test_body(&self) {
        rt::object!(locker = Locker::construct(self.isolate()));
        self.isolate().set_microtasks_policy(MicrotasksPolicy::Explicit);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_cancel_terminate_plain),
        );
        let context1 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let context2 = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            {
                rt::object!(context_scope = ContextScope::construct(context1));
                check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
                check!(
                    !self
                        .run_js(c"Promise.resolve().then(function() {terminate(); loop(); fail();})".p())
                        .base
                        .is_empty(),
                    c"!RunJS(\"Promise.resolve().then(function() {\" \"terminate(); loop(); fail();})\") .IsEmpty()"
                );
                check!(!try_catch.has_caught(), c"!try_catch.HasCaught()");
            }
            rt::object!(context_scope = ContextScope::construct(context2));
            check!(
                context2.eq(Ptr::to(&mut self.isolate().get_current_context())),
                c"context2 == isolate()->GetCurrentContext()"
            );
            check!(
                context2.eq(Ptr::to(&mut self.isolate().get_entered_or_microtask_context())),
                c"context2 == isolate()->GetEnteredOrMicrotaskContext()"
            );
            check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
            self.isolate().perform_microtask_checkpoint();
            check!(
                context2.eq(Ptr::to(&mut self.isolate().get_current_context())),
                c"context2 == isolate()->GetCurrentContext()"
            );
            check!(
                context2.eq(Ptr::to(&mut self.isolate().get_entered_or_microtask_context())),
                c"context2 == isolate()->GetEnteredOrMicrotaskContext()"
            );
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
            // Any further exectutions in this TryCatch scope would fail.
            check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
            check!(
                !self.i_isolate().stack_guard().check_terminate_execution(),
                c"!i_isolate()->stack_guard()->CheckTerminateExecution()"
            );
        }
        check!(
            !self.i_isolate().stack_guard().check_terminate_execution(),
            c"!i_isolate()->stack_guard()->CheckTerminateExecution()"
        );
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_in_microtask_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateInMicrotask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 905)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 905), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 905), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateInMicrotaskTest>(TestFactoryImpl::<ThreadTerminationTestTerminateInMicrotaskTest>::new_thread_termination_test_terminate_in_microtask_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateInMicrotaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateInMicrotaskTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateInMicrotaskTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateInMicrotaskTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateInMicrotaskTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateInMicrotaskTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateInMicrotaskTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateInMicrotaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateInMicrotaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateInMicrotaskTestVtable {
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

pub unsafe fn termination_microtask(data: Local<Data>) {
    let isolate = Isolate::get_current();
    // Make sure the C++ microtask executes code it the right context.
    check!(isolate.get_current_context().base.is_empty(), c"isolate->GetCurrentContext().IsEmpty()");
    let context = *data.as_external().value(EXTERNAL_POINTER_TYPE_TAG_DEFAULT).cast::<Local<Context>>();
    isolate.terminate_execution();
    rt::object!(context_scope = ContextScope::construct(context));
    compile_run_context(context, Ptr::new(rt::EMPTY.as_ptr()));
}

pub unsafe fn termination_microtask_plain(p0: usize) { termination_microtask(rt::same_bytes(p0)) }

pub unsafe fn unreachable_microtask(data: Local<Data>) { unreachable!() }

pub unsafe fn unreachable_microtask_plain(p0: usize) { unreachable_microtask(rt::same_bytes(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateInApiMicrotaskTest {
    pub base: ThreadTerminationTest,
}

rt::derives!(ThreadTerminationTestTerminateInApiMicrotaskTest, base: ThreadTerminationTest);

impl ThreadTerminationTestTerminateInApiMicrotaskTest {
    pub unsafe fn test_body(&self) {
        rt::object!(locker = Locker::construct(self.isolate()));
        self.isolate().set_microtasks_policy(MicrotasksPolicy::Explicit);
        let _scope = rt::scoped(HandleScope::new(self.isolate()));
        let global = self.create_global_template(
            self.isolate(),
            Some(terminate_current_thread_plain),
            Some(do_loop_cancel_terminate_plain),
        );
        let mut context = Context::make(
            self.isolate(),
            Ptr::null(),
            MaybeLocal::from_local(global),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        {
            rt::object!(try_catch = TryCatch::construct(self.isolate()));
            {
                rt::object!(context_scope = ContextScope::construct(context));
                check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
                let microtask_queue = context.get_microtask_queue();
                microtask_queue.cast::<MicrotaskQueue>().enqueue_microtask_isolate_fn_data(
                    self.isolate(),
                    Some(termination_microtask_plain),
                    Local::from_local_external(External::make(
                        self.isolate(),
                        context.p().cast(),
                        EXTERNAL_POINTER_TYPE_TAG_DEFAULT,
                    )),
                );
                microtask_queue.cast::<MicrotaskQueue>().enqueue_microtask_isolate_fn_data(
                    self.isolate(),
                    Some(unreachable_microtask_plain),
                    Local::from_local_primitive(undefined(self.isolate())),
                );
            }
            // Trigger microtask checkpoint without active context.
            self.isolate().perform_microtask_checkpoint();
            check!(try_catch.has_caught(), c"try_catch.HasCaught()");
            check!(try_catch.has_terminated(), c"try_catch.HasTerminated()");
            check!(self.isolate().is_execution_terminating(), c"isolate()->IsExecutionTerminating()");
        }
        check!(!self.isolate().is_execution_terminating(), c"!isolate()->IsExecutionTerminating()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_in_api_microtask_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadTerminationTest".p(), rt::zeroed!(allocator<i8>))).0), c"TerminateInApiMicrotask".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 955)).0), get_type_id_thread_termination_test(), SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 955), SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(c"../../test/unittests/execution/thread-termination-unittest.cc".p(), 955), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadTerminationTestTerminateInApiMicrotaskTest>(TestFactoryImpl::<ThreadTerminationTestTerminateInApiMicrotaskTest>::new_thread_termination_test_terminate_in_api_microtask_test())).0).release().cast())
    };
}

impl ThreadTerminationTestTerminateInApiMicrotaskTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadTerminationTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadTerminationTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateInApiMicrotaskTestVtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTestTerminateInApiMicrotaskTest),
    pub delete: unsafe fn(*mut ThreadTerminationTestTerminateInApiMicrotaskTest),
    pub set_up: unsafe fn(*mut ThreadTerminationTestTerminateInApiMicrotaskTest),
    pub tear_down: unsafe fn(*mut ThreadTerminationTestTerminateInApiMicrotaskTest),
    pub test_body: unsafe fn(*mut ThreadTerminationTestTerminateInApiMicrotaskTest),
    pub setup: unsafe fn(*mut ThreadTerminationTestTerminateInApiMicrotaskTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTestTerminateInApiMicrotaskTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ThreadTerminationTestTerminateInApiMicrotaskTestVtable {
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
