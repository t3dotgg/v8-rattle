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

use crate::include::cppgc::allocation::{
    CanContainMixins, MakeGarbageCollectedTraitInternalAllocationDispatcher, make_garbage_collected,
};
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{EXTERNAL_POINTER_TYPE_TAG_DEFAULT, External};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::Locker;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::MicrotasksPolicy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{NONE, Object, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{Integer, Name, NewStringType, String, undefined};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature, Template};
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
use crate::lib::string::basic_string;
use crate::src::api::api::{Utils, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq, check_gt, unreachable};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::ConstVector;
use crate::src::debug::debug_interface::{get_bigint_description, get_bigint_string_value, set_console_delegate};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::{isolate, microtask_queue};
use crate::src::execution::execution::{Execution, MessageHandling};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::objects;
use crate::src::objects::string::New;
use crate::test_::unittests::api::api_test_utils::compile_run_context;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_thread_termination_test;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
};
use crate::testing::gmock_support::{IsStringMatcherP, is_string};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

pub static SEMAPHORE: rt::Global<*mut Semaphore> = rt::Global::new(std::ptr::null_mut::<Semaphore>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorThread {
    pub base: Thread,
    pub isolate: *mut Isolate,
}

impl TerminatorThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut isolate::Isolate) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"TerminatorThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TERMINATOR_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate as *mut Isolate;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Semaphore::wait(*SEMAPHORE.p());
        // We need this because is_execution_terminating accesses the main pointer
        // cage base through ReadOnlyRoots::address_at.
        check!(!Isolate::is_execution_terminating((*this).isolate), c"!isolate_->IsExecutionTerminating()");
        Isolate::terminate_execution((*this).isolate);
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
    unsafe fn destroy(this: *mut TerminatorThread) { TerminatorThread::destroy(this) }
}

pub static TERMINATOR_THREAD_VTABLE: rt::Const<(rt::VTable<TerminatorThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TerminatorThreadVtable {
        destroy: TerminatorThread::destroy,
        delete: |p0| unsafe {
            TerminatorThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: TerminatorThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
    },
},));

pub unsafe fn signal(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    Semaphore::signal(*SEMAPHORE.p());
}

pub unsafe fn compile_run(context: Local<Context>, source: Local<String>) -> MaybeLocal<Value> {
    let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
        context,
        source,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    Script::run(Local::<Script>::arrow(&raw const script), context)
}

pub unsafe fn do_loop(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::object!(try_catch = TryCatch::construct(FunctionCallbackInfo::<Value>::get_isolate(info)));
    check!(
        !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let result = compile_run_context(Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)), c"function f() {  var term = true;  try {    while(true) {      if (term) terminate();      term = false;    }    fail();  } catch(e) {    fail();  }}f()".as_ptr());
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    check!(Value::is_null(Local::<Value>::arrow(&TryCatch::exception(try_catch))), c"try_catch.Exception()->IsNull()");
    check!(TryCatch::message(try_catch).base.base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!TryCatch::can_continue(try_catch), c"!try_catch.CanContinue()");
    check!(
        Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

pub unsafe fn fail(info: *const FunctionCallbackInfo<Value>) { unreachable!() }

pub unsafe fn loop_(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(
        !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let result = compile_run_context(
        Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"try { doloop(); fail(); } catch(e) { fail(); }".as_ptr(),
    );
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(
        Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

pub unsafe fn terminate_current_thread(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(
        !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    Isolate::terminate_execution(FunctionCallbackInfo::<Value>::get_isolate(info));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest {
    pub base: WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
}

impl ThreadTerminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::construct(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const THREAD_TERMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::destroy(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        );
    }

    #[inline]
    pub unsafe fn test_terminating_from_other_thread(this: *mut Self, source: *const i8) {
        let p = rt::operator_new(size_of::<Semaphore>()) as *mut Semaphore;
        Semaphore::construct(p, 0);
        *SEMAPHORE.p() = p;
        rt::object!(
            thread = TerminatorThread::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = Self::create_global_template(
            this,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(signal),
            Some(do_loop),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source);
        check!(result.is_empty(), c"result.IsEmpty()");
        Thread::join(thread as *mut Thread);
        let p_2 = *SEMAPHORE.p();
        if !p_2.is_null() {
            Semaphore::destroy(p_2);
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        *SEMAPHORE.p() = std::ptr::null_mut::<Semaphore>();
    }

    #[inline]
    pub unsafe fn test_terminating_from_current_thread(this: *mut Self, source: *const i8) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = Self::create_global_template(
            this,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        let result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, source);
        check!(result.is_empty(), c"result.IsEmpty()");
    }

    #[inline]
    pub unsafe fn create_global_template(
        this: *mut Self,
        isolate: *mut Isolate,
        terminate: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        doloop: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    ) -> Local<ObjectTemplate> {
        let global = ObjectTemplate::make(isolate, Local::<FunctionTemplate>::new());
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"terminate".as_ptr(),
            )),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                terminate,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"fail".as_ptr(),
            )),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(fail),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"loop".as_ptr(),
            )),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(loop_),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set(
            Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template,
            Local::<Name>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"doloop".as_ptr(),
            )),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                doloop,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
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
        type_info: std::ptr::null(),
        slots: ThreadTerminationTestVtable {
            destroy: ThreadTerminationTest::destroy,
            delete: |p0| unsafe {
                ThreadTerminationTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn do_loop_no_call(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::object!(try_catch = TryCatch::construct(FunctionCallbackInfo::<Value>::get_isolate(info)));
    check!(
        !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let result = compile_run_context(
        Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"var term = true;while(true) {  if (term) terminate();  term = false;}".as_ptr(),
    );
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    check!(Value::is_null(Local::<Value>::arrow(&TryCatch::exception(try_catch))), c"try_catch.Exception()->IsNull()");
    check!(TryCatch::message(try_catch).base.base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!TryCatch::can_continue(try_catch), c"!try_catch.CanContinue()");
    check!(
        Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

/// Test that a single thread of JavaScript execution can terminate
/// itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        // Run a loop that will be infinite if thread termination does not work.
        let mut result = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr(),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
        // Test that we can run the code again after thread termination.
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr());
        check!(result.is_empty(), c"result.IsEmpty()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateOnlyV8ThreadFromThreadItself".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    191,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                191,
            ),
            UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest>::new_thread_termination_test_terminate_only_v8_thread_from_thread_itself_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can terminate
        // itself.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTestVtable {
        destroy: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that a single thread of JavaScript execution can terminate
/// itself in a loop that performs no calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_no_call),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        // Run a loop that will be infinite if thread termination does not work.
        let mut result = WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            *TEST_BODY_SOURCE.p(),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        // Test that we can run the code again after thread termination.
        result = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *TEST_BODY_SOURCE.p());
        check!(result.is_empty(), c"result.IsEmpty()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_only_v8_thread_from_thread_itself_no_loop_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateOnlyV8ThreadFromThreadItselfNoLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    210,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                210,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                210,
            ),
            UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest>::new_thread_termination_test_terminate_only_v8_thread_from_thread_itself_no_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Run a loop that will be infinite if thread termination does not work.
pub static TEST_BODY_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr());

impl ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_THREAD_ITSELF_NO_LOOP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can terminate
        // itself in a loop that performs no calls.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTestVtable {
        destroy: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateOnlyV8ThreadFromThreadItselfNoLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that a single thread of JavaScript execution can be terminated
/// from the side by another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Run a loop that will be infinite if thread termination does not work.
        ThreadTerminationTest::test_terminating_from_other_thread(
            this as *mut ThreadTerminationTest,
            c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_only_v8_thread_from_other_thread_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateOnlyV8ThreadFromOtherThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    229,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                229,
            ),
            UniquePtrThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest>::new_thread_termination_test_terminate_only_v8_thread_from_other_thread_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_ONLY_V8_THREAD_FROM_OTHER_THREAD_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can be terminated
        // from the side by another thread.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTestVtable {
        destroy: ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateOnlyV8ThreadFromOtherThreadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Test that execution can be terminated from within JSON.stringify.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateJsonStringifyTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateJsonStringifyTest {
    pub unsafe fn test_body(this: *mut Self) {
        ThreadTerminationTest::test_terminating_from_current_thread(
            this as *mut ThreadTerminationTest,
            c"var x = [];x[2**31]=1;terminate();JSON.stringify(x);fail();".as_ptr(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_json_stringify_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateJsonStringifyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateJsonStringify".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    236,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                236,
            ),
            UniquePtrThreadTerminationTestTerminateJsonStringifyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateJsonStringifyTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateJsonStringifyTest>::new_thread_termination_test_terminate_json_stringify_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateJsonStringifyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_JSON_STRINGIFY_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that execution can be terminated from within JSON.stringify.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateJsonStringifyTestVtable {
        destroy: ThreadTerminationTestTerminateJsonStringifyTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateJsonStringifyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateJsonStringifyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntMultiplicationTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateBigIntMultiplicationTest {
    pub unsafe fn test_body(this: *mut Self) {
        ThreadTerminationTest::test_terminating_from_current_thread(
            this as *mut ThreadTerminationTest,
            c"terminate();var a = 5n ** 555555n;var b = 3n ** 3333333n;a * b;fail();".as_ptr(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_multiplication_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateBigIntMultiplicationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateBigIntMultiplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                245,
            ),
            UniquePtrThreadTerminationTestTerminateBigIntMultiplicationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateBigIntMultiplicationTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateBigIntMultiplicationTest>::new_thread_termination_test_terminate_bigint_multiplication_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateBigIntMultiplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_BIGINT_MULTIPLICATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntMultiplicationTestVtable {
        destroy: ThreadTerminationTestTerminateBigIntMultiplicationTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateBigIntMultiplicationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateBigIntMultiplicationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        ThreadTerminationTest::test_terminating_from_current_thread(this as *mut ThreadTerminationTest, c"function foo(a, b) { return a * b; }%PrepareFunctionForOptimization(foo);foo(1n, 2n);foo(1n, 2n);%OptimizeFunctionOnNextCall(foo);foo(1n, 2n);var a = 5n ** 555555n;var b = 3n ** 3333333n;terminate();foo(a, b);fail();".as_ptr());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_optimized_bigint_multiplication_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateOptimizedBigIntMultiplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    254,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                254,
            ),
            UniquePtrThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest>::new_thread_termination_test_terminate_optimized_bigint_multiplication_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_MULTIPLICATION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTestVtable {
        destroy: ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateOptimizedBigIntMultiplicationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntDivisionTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateBigIntDivisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        ThreadTerminationTest::test_terminating_from_current_thread(
            this as *mut ThreadTerminationTest,
            c"var a = 2n ** 2222222n;var b = 3n ** 333333n;terminate();a / b;fail();".as_ptr(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_division_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateBigIntDivisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateBigIntDivision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    270,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                270,
            ),
            UniquePtrThreadTerminationTestTerminateBigIntDivisionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateBigIntDivisionTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateBigIntDivisionTest>::new_thread_termination_test_terminate_bigint_division_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateBigIntDivisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_BIGINT_DIVISION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntDivisionTestVtable {
        destroy: ThreadTerminationTestTerminateBigIntDivisionTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateBigIntDivisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateBigIntDivisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateOptimizedBigIntDivisionTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateOptimizedBigIntDivisionTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        ThreadTerminationTest::test_terminating_from_current_thread(this as *mut ThreadTerminationTest, c"function foo(a, b) { return a / b; }%PrepareFunctionForOptimization(foo);foo(3n, 2n);foo(3n, 2n);%OptimizeFunctionOnNextCall(foo);foo(3n, 2n);var a = 2n ** 2222222n;var b = 3n ** 333333n;terminate();foo(a, b);fail();".as_ptr());
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_optimized_bigint_division_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateOptimizedBigIntDivisionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateOptimizedBigIntDivision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    279,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                279,
            ),
            UniquePtrThreadTerminationTestTerminateOptimizedBigIntDivisionTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<ThreadTerminationTestTerminateOptimizedBigIntDivisionTest>,
                >(TestFactoryImplVtable::<
                    ThreadTerminationTestTerminateOptimizedBigIntDivisionTest,
                >::new_thread_termination_test_terminate_optimized_bigint_division_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateOptimizedBigIntDivisionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_OPTIMIZED_BIGINT_DIVISION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateOptimizedBigIntDivisionTestVtable {
        destroy: ThreadTerminationTestTerminateOptimizedBigIntDivisionTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateOptimizedBigIntDivisionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateOptimizedBigIntDivisionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntToStringTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateBigIntToStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        ThreadTerminationTest::test_terminating_from_current_thread(
            this as *mut ThreadTerminationTest,
            c"var a = 2n ** 2222222n;terminate();a.toString();fail();".as_ptr(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_to_string_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateBigIntToStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateBigIntToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    295,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                295,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                295,
            ),
            UniquePtrThreadTerminationTestTerminateBigIntToStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateBigIntToStringTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateBigIntToStringTest>::new_thread_termination_test_terminate_bigint_to_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateBigIntToStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_BIGINT_TO_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntToStringTestVtable {
        destroy: ThreadTerminationTestTerminateBigIntToStringTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateBigIntToStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateBigIntToStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateBigIntFromStringTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateBigIntFromStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        ThreadTerminationTest::test_terminating_from_current_thread(
            this as *mut ThreadTerminationTest,
            c"var a = '12344567890'.repeat(100000);\nterminate();\nBigInt(a);\nfail();\n".as_ptr(),
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_bigint_from_string_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateBigIntFromStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateBigIntFromString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrThreadTerminationTestTerminateBigIntFromStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateBigIntFromStringTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateBigIntFromStringTest>::new_thread_termination_test_terminate_bigint_from_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateBigIntFromStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_BIGINT_FROM_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateBigIntFromStringTestVtable {
        destroy: ThreadTerminationTestTerminateBigIntFromStringTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateBigIntFromStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateBigIntFromStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateGetBigIntDescriptionTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateGetBigIntDescriptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let mut val =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"1n << (64n * 20000n)".as_ptr(),
            );
        check!(Value::is_bigint(Local::<Value>::arrow(&raw const val)), c"val->IsBigInt()");
        let mut bigint = val.as_bigint();
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        Isolate::terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let mut desc = get_bigint_description(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            bigint,
        );
        check!(!desc.base.base.is_empty(), c"!desc.IsEmpty()");
        check_gt!(String::length(Local::<String>::arrow(&raw const desc)), 0, c"desc->Length() > 0");
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        // Subsequent JS execution must be terminated, proving termination was
        // preserved.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let res = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1 + 1".as_ptr());
            check!(res.is_empty(), c"res.IsEmpty()");
            check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        }
        // Cancel termination for cleanup and value verification.
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        // Verify that the description matches the BigInt value.
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"bigint".as_ptr(),
            )),
            Local::<Value>::from_local_bigint(bigint),
        )
        .check();
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"desc".as_ptr(),
            )),
            Local::<Value>::from_local(desc),
        )
        .check();
        let mut check =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"desc === '0x' + bigint.toString(16) + 'n'".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const check)), c"check->IsTrue()");
        let mut parsed =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"BigInt(desc.slice(0, -1)) === bigint".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const parsed)), c"parsed->IsTrue()");
        val = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"-(1n << (64n * 20000n))".as_ptr(),
        );
        check!(Value::is_bigint(Local::<Value>::arrow(&raw const val)), c"val->IsBigInt()");
        bigint = val.as_bigint();
        Isolate::terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        desc = get_bigint_description(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            bigint,
        );
        check!(!desc.base.base.is_empty(), c"!desc.IsEmpty()");
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"bigint".as_ptr(),
            )),
            Local::<Value>::from_local_bigint(bigint),
        )
        .check();
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"desc".as_ptr(),
            )),
            Local::<Value>::from_local(desc),
        )
        .check();
        check =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"desc === '-0x' + (-bigint).toString(16) + 'n'".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const check)), c"check->IsTrue()");
        parsed =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"-BigInt(desc.slice(1, -1)) === bigint".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const parsed)), c"parsed->IsTrue()");
        // When an external TryCatch is active during an interrupted
        // get_bigint_description call, it should not be left in a terminated state,
        // while subsequent JS execution should still terminate.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            Isolate::terminate_execution(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ));
            desc = get_bigint_description(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), bigint);
            check!(!desc.base.base.is_empty(), c"!desc.IsEmpty()");
            check!(
                !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::i_isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"!i_isolate()->has_exception()"
            );
            check!(!TryCatch::has_terminated(try_catch), c"!try_catch.HasTerminated()");
            check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
            check!(TryCatch::can_continue(try_catch), c"try_catch.CanContinue()");
            let res = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1 + 1".as_ptr());
            check!(res.is_empty(), c"res.IsEmpty()");
            check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
            TryCatch::reset(try_catch);
            Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ));
        }
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_get_bigint_description_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateGetBigIntDescriptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateGetBigIntDescription".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                311,
            ),
            UniquePtrThreadTerminationTestTerminateGetBigIntDescriptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateGetBigIntDescriptionTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateGetBigIntDescriptionTest>::new_thread_termination_test_terminate_get_bigint_description_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateGetBigIntDescriptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_DESCRIPTION_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateGetBigIntDescriptionTestVtable {
        destroy: ThreadTerminationTestTerminateGetBigIntDescriptionTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateGetBigIntDescriptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateGetBigIntDescriptionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateGetBigIntStringValueTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateGetBigIntStringValueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let mut val =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"1n << (64n * 20000n)".as_ptr(),
            );
        check!(Value::is_bigint(Local::<Value>::arrow(&raw const val)), c"val->IsBigInt()");
        let mut bigint = val.as_bigint();
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        Isolate::terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let mut str_ = get_bigint_string_value(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            bigint,
        );
        check!(!str_.base.base.is_empty(), c"!str.IsEmpty()");
        check_gt!(String::length(Local::<String>::arrow(&raw const str_)), 0, c"str->Length() > 0");
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        // Subsequent JS execution must be terminated, proving termination was
        // preserved.
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            let res = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1 + 1".as_ptr());
            check!(res.is_empty(), c"res.IsEmpty()");
            check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        }
        // Cancel termination for cleanup and value verification.
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        // Verify that the string value matches the BigInt value.
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"bigint".as_ptr(),
            )),
            Local::<Value>::from_local_bigint(bigint),
        )
        .check();
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"str".as_ptr(),
            )),
            Local::<Value>::from_local(str_),
        )
        .check();
        let mut check =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"str === '0x' + bigint.toString(16)".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const check)), c"check->IsTrue()");
        let mut parsed =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"BigInt(str) === bigint".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const parsed)), c"parsed->IsTrue()");
        val = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"-(1n << (64n * 20000n))".as_ptr(),
        );
        check!(Value::is_bigint(Local::<Value>::arrow(&raw const val)), c"val->IsBigInt()");
        bigint = val.as_bigint();
        Isolate::terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        str_ = get_bigint_string_value(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            bigint,
        );
        check!(!str_.base.base.is_empty(), c"!str.IsEmpty()");
        check!(
            !isolate::Isolate::has_exception(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!i_isolate()->has_exception()"
        );
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"bigint".as_ptr(),
            )),
            Local::<Value>::from_local_bigint(bigint),
        )
        .check();
        Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::new_string(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"str".as_ptr(),
            )),
            Local::<Value>::from_local(str_),
        )
        .check();
        check =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"str === '-0x' + (-bigint).toString(16)".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const check)), c"check->IsTrue()");
        parsed =
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"-BigInt(str.slice(1)) === bigint".as_ptr(),
            );
        check!(Value::is_true(Local::<Value>::arrow(&raw const parsed)), c"parsed->IsTrue()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_get_bigint_string_value_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateGetBigIntStringValueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateGetBigIntStringValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrThreadTerminationTestTerminateGetBigIntStringValueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateGetBigIntStringValueTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateGetBigIntStringValueTest>::new_thread_termination_test_terminate_get_bigint_string_value_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateGetBigIntStringValueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_GET_BIGINT_STRING_VALUE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateGetBigIntStringValueTestVtable {
        destroy: ThreadTerminationTestTerminateGetBigIntStringValueTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateGetBigIntStringValueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateGetBigIntStringValueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn loop_get_property(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    rt::object!(try_catch = TryCatch::construct(FunctionCallbackInfo::<Value>::get_isolate(info)));
    check!(
        !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    // trigger stack check.
    let result = compile_run_context(Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)), c"function f() {  try {    while(true) {      terminate_or_return_object().x;    }    fail();  } catch(e) {    (function() {})();    fail();  }}f()".as_ptr());
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    check!(Value::is_null(Local::<Value>::arrow(&TryCatch::exception(try_catch))), c"try_catch.Exception()->IsNull()");
    check!(TryCatch::message(try_catch).base.base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!TryCatch::can_continue(try_catch), c"!try_catch.CanContinue()");
    check!(
        Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

pub static CALL_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn terminate_or_return_object(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    *CALL_COUNT.p() = (*CALL_COUNT.p()).wrapping_add(1);
    if *CALL_COUNT.p() == 10 {
        check!(
            !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
            c"!info.GetIsolate()->IsExecutionTerminating()"
        );
        Isolate::terminate_execution(FunctionCallbackInfo::<Value>::get_isolate(info));
        return;
    }
    let result = Object::make(FunctionCallbackInfo::<Value>::get_isolate(info));
    let context = Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info));
    let val = Object::set(
        Local::<Object>::arrow(&raw const result),
        context,
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            c"x".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
        Local::<Value>::from_local_integer(Integer::make(FunctionCallbackInfo::<Value>::get_isolate(info), 42)),
    );
    check!(Maybe::<bool>::from_just(&raw const val), c"val.FromJust()");
    ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
}

/// Test that we correctly handle termination exceptions if they are
/// triggered by the creation of error objects in connection with ICs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateLoadICExceptionTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateLoadICExceptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ObjectTemplate::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::set(Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"terminate_or_return_object".as_ptr())), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(terminate_or_return_object), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        Template::set(Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"fail".as_ptr())), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(fail), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        Template::set(Local::<ObjectTemplate>::arrow(&raw const global) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"loop".as_ptr())), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(loop_get_property), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        // Run a loop that will be infinite if thread termination does not work.
        *CALL_COUNT.p() = 0;
        let mut result = compile_run_context(
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            *THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_BODY_SOURCE.p(),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
        // Test that we can run the code again after thread termination.
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        *CALL_COUNT.p() = 0;
        result = compile_run_context(
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            *THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_BODY_SOURCE.p(),
        );
        check!(result.is_empty(), c"result.IsEmpty()");
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_load_ic_exception_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateLoadICExceptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateLoadICException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    487,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                487,
            ),
            UniquePtrThreadTerminationTestTerminateLoadICExceptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateLoadICExceptionTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateLoadICExceptionTest>::new_thread_termination_test_terminate_load_ic_exception_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

/// Run a loop that will be infinite if thread termination does not work.
pub static THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_TEST_BODY_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr());

impl ThreadTerminationTestTerminateLoadICExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_LOAD_IC_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that we correctly handle termination exceptions if they are
        // triggered by the creation of error objects in connection with ICs.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateLoadICExceptionTestVtable {
        destroy: ThreadTerminationTestTerminateLoadICExceptionTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateLoadICExceptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateLoadICExceptionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

pub unsafe fn do_loop_cancel_terminate(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    rt::object!(try_catch = TryCatch::construct(isolate));
    check!(!Isolate::is_execution_terminating(isolate), c"!isolate->IsExecutionTerminating()");
    let result = compile_run_context(
        Isolate::get_current_context(isolate),
        c"var term = true;while(true) {  if (term) terminate();  term = false;}fail();".as_ptr(),
    );
    check!(result.is_empty(), c"result.IsEmpty()");
    check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    check!(Value::is_null(Local::<Value>::arrow(&TryCatch::exception(try_catch))), c"try_catch.Exception()->IsNull()");
    check!(TryCatch::message(try_catch).base.base.is_empty(), c"try_catch.Message().IsEmpty()");
    check!(!TryCatch::can_continue(try_catch), c"!try_catch.CanContinue()");
    check!(Isolate::is_execution_terminating(isolate), c"isolate->IsExecutionTerminating()");
    check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
    Isolate::cancel_terminate_execution(isolate);
    check!(!Isolate::is_execution_terminating(isolate), c"!isolate->IsExecutionTerminating()");
}

/// Test that a single thread of JavaScript execution can terminate
/// itself and then resume execution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_cancel_terminate),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        // Check that execution completed with correct return value.
        let result = MaybeLocal::<Value>::to_local_checked(&mut compile_run_context(
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
            c"try { doloop(); } catch(e) { fail(); } 'completed';".as_ptr(),
        ));
        check!(
            Maybe::<bool>::from_just_mut(&mut Value::equals(
                Local::<Value>::arrow(&raw const result),
                Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"completed".as_ptr()
                ))
            )),
            c"result->Equals(isolate()->GetCurrentContext(), NewString(\"completed\")) .FromJust()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_cancel_terminate_from_thread_itself_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateCancelTerminateFromThreadItself".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    539,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                539,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                539,
            ),
            UniquePtrThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest>::new_thread_termination_test_terminate_cancel_terminate_from_thread_itself_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_CANCEL_TERMINATE_FROM_THREAD_ITSELF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can terminate
        // itself and then resume execution.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTestVtable {
        destroy: ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateCancelTerminateFromThreadItselfTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn microtask_should_not_run(info: *const FunctionCallbackInfo<Value>) { unreachable!() }

pub unsafe fn microtask_loop_forever(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Enqueue another should-not-run task to ensure we clean out the queue
    // when we terminate.
    let t = Isolate::get_current_context(isolate);
    let object = Context::get_microtask_queue(Local::<Context>::arrow(&raw const t));
    microtask_queue::MicrotaskQueue::enqueue_microtask_isolate(
        object as *mut microtask_queue::MicrotaskQueue,
        isolate,
        MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            Isolate::get_current_context(isolate),
            Some(microtask_should_not_run),
            Local::<Data>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        )),
    );
    compile_run_context(Isolate::get_current_context(isolate), c"terminate(); while (true) { }".as_ptr());
    check!(Isolate::is_execution_terminating(isolate), c"isolate->IsExecutionTerminating()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p = rt::operator_new(size_of::<Semaphore>()) as *mut Semaphore;
        Semaphore::construct(p, 0);
        *SEMAPHORE.p() = p;
        rt::object!(
            thread = TerminatorThread::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        Isolate::set_microtasks_policy(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            MicrotasksPolicy::Explicit,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(signal),
            Some(do_loop),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let microtask_queue = Context::get_microtask_queue(Local::<Context>::arrow(&raw const context));
        microtask_queue::MicrotaskQueue::enqueue_microtask_isolate(
            microtask_queue as *mut microtask_queue::MicrotaskQueue,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                Some(microtask_loop_forever),
                Local::<Data>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            )),
        );
        // The second task should never be run because we bail out if we're
        // terminating.
        microtask_queue::MicrotaskQueue::enqueue_microtask_isolate(
            microtask_queue as *mut microtask_queue::MicrotaskQueue,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            MaybeLocal::<Function>::to_local_checked(&mut Function::make(
                context,
                Some(microtask_should_not_run),
                Local::<Data>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
            )),
        );
        Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        Isolate::cancel_terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        // Should not run microtask_should_not_run.
        Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        Thread::join(thread as *mut Thread);
        let p_2 = *SEMAPHORE.p();
        if !p_2.is_null() {
            Semaphore::destroy(p_2);
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        *SEMAPHORE.p() = std::ptr::null_mut::<Semaphore>();
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_from_other_thread_while_microtask_running_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateFromOtherThreadWhileMicrotaskRunning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    573,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                573,
            ),
            UniquePtrThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest>::new_thread_termination_test_terminate_from_other_thread_while_microtask_running_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_FROM_OTHER_THREAD_WHILE_MICROTASK_RUNNING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTestVtable {
        destroy: ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateFromOtherThreadWhileMicrotaskRunningTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static CALLBACK_COUNTER: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn counter_callback(isolate: *mut Isolate, data: *mut rt::c_void) {
    *CALLBACK_COUNTER.p() = (*CALLBACK_COUNTER.p()).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestPostponeTerminateExceptionTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestPostponeTerminateExceptionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        {
            // Postpone terminate execution interrupts.
            rt::object!(p1 = PostponeInterruptsScope::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), StackGuard::TERMINATE_EXECUTION));
            // API interrupts should still be triggered.
            Isolate::request_interrupt(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(counter_callback), std::ptr::null_mut::<rt::c_void>());
            check_eq!(0, *CALLBACK_COUNTER.p(), c"0 == callback_counter");
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                *TERMINATE_AND_LOOP.p(),
            );
            check!(!TryCatch::has_terminated(try_catch), c"!try_catch.HasTerminated()");
            check_eq!(1, *CALLBACK_COUNTER.p(), c"1 == callback_counter");
            {
                // Postpone API interrupts as well.
                rt::object!(
                    p2 =
                        PostponeInterruptsScope::construct(
                            WithIsolateScopeMixinVtable::<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >::i_isolate(
                                this as *const WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >
                            ),
                            StackGuard::API_INTERRUPT
                        )
                );
                // None of the two interrupts should trigger.
                Isolate::request_interrupt(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(counter_callback), std::ptr::null_mut::<rt::c_void>());
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, *TERMINATE_AND_LOOP.p());
                check!(!TryCatch::has_terminated(try_catch), c"!try_catch.HasTerminated()");
                check_eq!(1, *CALLBACK_COUNTER.p(), c"1 == callback_counter");
            }
            // Now the previously requested API interrupt should trigger.
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                *TERMINATE_AND_LOOP.p(),
            );
            check!(!TryCatch::has_terminated(try_catch), c"!try_catch.HasTerminated()");
            check_eq!(2, *CALLBACK_COUNTER.p(), c"2 == callback_counter");
        }
        // Now the previously requested terminate execution interrupt should trigger.
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(
            this as *mut WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
            c"for (var i = 0; i < 10000; i++);".as_ptr(),
        );
        check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
        check_eq!(2, *CALLBACK_COUNTER.p(), c"2 == callback_counter");
    }
}

pub static THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_postpone_terminate_exception_test_test_info() {
    *THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestPostponeTerminateExceptionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PostponeTerminateException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    609,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                609,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                609,
            ),
            UniquePtrThreadTerminationTestPostponeTerminateExceptionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestPostponeTerminateExceptionTest>>(TestFactoryImplVtable::<ThreadTerminationTestPostponeTerminateExceptionTest>::new_thread_termination_test_postpone_terminate_exception_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TERMINATE_AND_LOOP: rt::Global<*const i8> =
    rt::Global::new(c"terminate(); for (var i = 0; i < 10000; i++);".as_ptr());

impl ThreadTerminationTestPostponeTerminateExceptionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_POSTPONE_TERMINATE_EXCEPTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestPostponeTerminateExceptionTestVtable {
        destroy: ThreadTerminationTestPostponeTerminateExceptionTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestPostponeTerminateExceptionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestPostponeTerminateExceptionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn assert_finished_code_run(isolate: *mut Isolate) {
    rt::object!(try_catch = TryCatch::construct(isolate));
    compile_run_context(Isolate::get_current_context(isolate), c"for (var i = 0; i < 10000; i++);".as_ptr());
    check!(!TryCatch::has_terminated(try_catch), c"!try_catch.HasTerminated()");
}

pub unsafe fn request_termiante_and_call_api(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    Isolate::terminate_execution(FunctionCallbackInfo::<Value>::get_isolate(info));
    assert_finished_code_run(FunctionCallbackInfo::<Value>::get_isolate(info));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestErrorObjectAfterTerminationTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestErrorObjectAfterTerminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        Isolate::terminate_execution(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        ));
        let error = Exception::error(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"error".as_ptr()), Local::<Value>::new());
        check!(Value::is_native_error(Local::<Value>::arrow(&raw const error)), c"error->IsNativeError()");
    }
}

pub static THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_error_object_after_termination_test_test_info() {
    *THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestErrorObjectAfterTerminationTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ErrorObjectAfterTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    665,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                665,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                665,
            ),
            UniquePtrThreadTerminationTestErrorObjectAfterTerminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestErrorObjectAfterTerminationTest>>(TestFactoryImplVtable::<ThreadTerminationTestErrorObjectAfterTerminationTest>::new_thread_termination_test_error_object_after_termination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestErrorObjectAfterTerminationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_ERROR_OBJECT_AFTER_TERMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestErrorObjectAfterTerminationTestVtable {
        destroy: ThreadTerminationTestErrorObjectAfterTerminationTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestErrorObjectAfterTerminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestErrorObjectAfterTerminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn inner_try_call_terminate(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    check!(
        !Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let global = Context::global(Local::<Context>::arrow(&Isolate::get_current_context(isolate)));
    let loop_ = Local::<Function>::cast(MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const global),
        Isolate::get_current_context(isolate),
        Local::<Value>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"loop".as_ptr(),
            NewStringType::Normal,
            -1,
        ))),
    )));
    let mut exception = MaybeDirectHandle::<objects::Object>::new();
    let result =
        Execution::try_call(
            isolate as *mut isolate::Isolate,
            DirectHandle::<objects::Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_function(
                Local::<Function>::deref(&raw const loop_),
            )),
            DirectHandle::<objects::Object>::from_direct_handle_js_receiver(Utils::open_direct_handle_object(Local::<
                Object,
            >::deref(
                &raw const global,
            ))),
            ConstVector::<DirectHandle<objects::Object>>::new(),
            MessageHandling::Report,
            &raw mut exception,
        );
    check!(result.is_null(), c"result.is_null()");
    check!(exception.is_null(), c"exception.is_null()");
    // try_call reschedules the termination exception.
    check!(
        Isolate::is_execution_terminating(FunctionCallbackInfo::<Value>::get_isolate(info)),
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminationInInnerTryCallTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminationInInnerTryCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global_template = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_no_call),
        );
        Template::set(Local::<ObjectTemplate>::arrow(&raw const global_template) as *mut Template, Local::<Name>::from_local(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::new_string(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"inner_try_call_terminate".as_ptr())), Local::<Data>::from_local_function_template(FunctionTemplate::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(inner_try_call_terminate), Local::<Data>::new(), Local::<Signature>::new(), 0, ConstructorBehavior::Allow, SideEffectType::HasSideEffect, std::ptr::null::<CFunction>(), 0, 0, 0)), NONE);
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"inner_try_call_terminate()".as_ptr());
            check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
            // Any further exectutions in this TryCatch scope would fail.
            check!(
                Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"isolate()->IsExecutionTerminating()"
            );
        }
        // Leaving the TryCatch cleared the termination exception.
        let result = Value::int32_value(
            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"2 + 2".as_ptr(),
            )),
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        check_eq!(4, Maybe::<i32>::from_just(&raw const result), c"4 == result.FromJust()");
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_termination_in_inner_try_call_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminationInInnerTryCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminationInInnerTryCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    695,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                695,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                695,
            ),
            UniquePtrThreadTerminationTestTerminationInInnerTryCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminationInInnerTryCallTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminationInInnerTryCallTest>::new_thread_termination_test_termination_in_inner_try_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminationInInnerTryCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATION_IN_INNER_TRY_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminationInInnerTryCallTestVtable {
        destroy: ThreadTerminationTestTerminationInInnerTryCallTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminationInInnerTryCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminationInInnerTryCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateAndTryCallTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateAndTryCallTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_cancel_terminate),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            check!(
                !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"!isolate()->IsExecutionTerminating()"
            );
            // Terminate execution has been triggered inside try_call, but re-requested
            // to trigger later.
            check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"terminate(); reference_error();".as_ptr()).is_empty(), c"TryRunJS(\"terminate(); reference_error();\").IsEmpty()");
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            check!(
                !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"!isolate()->IsExecutionTerminating()"
            );
            let value = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
                Local::<Value>::from_local(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::new_string(
                    this as *mut WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                    c"terminate".as_ptr(),
                )),
            ));
            check!(Value::is_function(Local::<Value>::arrow(&raw const value)), c"value->IsFunction()");
            // Any further executions in this TryCatch scope fail.
            check!(
                !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"!isolate()->IsExecutionTerminating()"
            );
            check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"1 + 1".as_ptr()).is_empty(), c"TryRunJS(\"1 + 1\").IsEmpty()");
            check!(
                Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"isolate()->IsExecutionTerminating()"
            );
        }
        // Leaving the TryCatch cleared the termination exception.
        let result = Value::int32_value(
            Local::<Value>::arrow(&WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"2 + 2".as_ptr(),
            )),
            Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )),
        );
        check_eq!(4, Maybe::<i32>::from_just(&raw const result), c"4 == result.FromJust()");
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_and_try_call_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateAndTryCallTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateAndTryCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    717,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                717,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                717,
            ),
            UniquePtrThreadTerminationTestTerminateAndTryCallTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateAndTryCallTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateAndTryCallTest>::new_thread_termination_test_terminate_and_try_call_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateAndTryCallTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_AND_TRY_CALL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateAndTryCallTestVtable {
        destroy: ThreadTerminationTestTerminateAndTryCallTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateAndTryCallTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateAndTryCallTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleImpl {
    pub base: ConsoleDelegate,
}

impl ConsoleImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ConsoleDelegate::new() };
        this.base.base.vptr = &raw const CONSOLE_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConsoleDelegate::destroy(this as *mut ConsoleDelegate); }
}

impl New for ConsoleImpl {
    #[inline(always)]
    unsafe fn new() -> Self { ConsoleImpl::new() }
}

impl ConsoleImpl {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn log(this: *mut Self, info: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        compile_run_context(Isolate::get_current_context(Isolate::get_current()), c"1 + 1".as_ptr());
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
    type_info: std::ptr::null(),
    slots: ConsoleImplVtable {
        trace: ConsoleImpl::trace,
        debug: |p0, p1, p2| unsafe { ConsoleDelegate::debug(p0 as *mut ConsoleDelegate, p1, p2) },
        error: |p0, p1, p2| unsafe { ConsoleDelegate::error(p0 as *mut ConsoleDelegate, p1, p2) },
        info: |p0, p1, p2| unsafe { ConsoleDelegate::info(p0 as *mut ConsoleDelegate, p1, p2) },
        log: ConsoleImpl::log,
        warn: |p0, p1, p2| unsafe { ConsoleDelegate::warn(p0 as *mut ConsoleDelegate, p1, p2) },
        dir: |p0, p1, p2| unsafe { ConsoleDelegate::dir(p0 as *mut ConsoleDelegate, p1, p2) },
        dir_xml: |p0, p1, p2| unsafe { ConsoleDelegate::dir_xml(p0 as *mut ConsoleDelegate, p1, p2) },
        table: |p0, p1, p2| unsafe { ConsoleDelegate::table(p0 as *mut ConsoleDelegate, p1, p2) },
        trace_2: |p0, p1, p2| unsafe {
            ConsoleDelegate::trace_console_call_arguments(p0 as *mut ConsoleDelegate, p1, p2)
        },
        group: |p0, p1, p2| unsafe { ConsoleDelegate::group(p0 as *mut ConsoleDelegate, p1, p2) },
        group_collapsed: |p0, p1, p2| unsafe { ConsoleDelegate::group_collapsed(p0 as *mut ConsoleDelegate, p1, p2) },
        group_end: |p0, p1, p2| unsafe { ConsoleDelegate::group_end(p0 as *mut ConsoleDelegate, p1, p2) },
        clear: |p0, p1, p2| unsafe { ConsoleDelegate::clear(p0 as *mut ConsoleDelegate, p1, p2) },
        count: |p0, p1, p2| unsafe { ConsoleDelegate::count(p0 as *mut ConsoleDelegate, p1, p2) },
        count_reset: |p0, p1, p2| unsafe { ConsoleDelegate::count_reset(p0 as *mut ConsoleDelegate, p1, p2) },
        assert_: |p0, p1, p2| unsafe { ConsoleDelegate::assert(p0 as *mut ConsoleDelegate, p1, p2) },
        profile: |p0, p1, p2| unsafe { ConsoleDelegate::profile(p0 as *mut ConsoleDelegate, p1, p2) },
        profile_end: |p0, p1, p2| unsafe { ConsoleDelegate::profile_end(p0 as *mut ConsoleDelegate, p1, p2) },
        time: |p0, p1, p2| unsafe { ConsoleDelegate::time(p0 as *mut ConsoleDelegate, p1, p2) },
        time_log: |p0, p1, p2| unsafe { ConsoleDelegate::time_log(p0 as *mut ConsoleDelegate, p1, p2) },
        time_end: |p0, p1, p2| unsafe { ConsoleDelegate::time_end(p0 as *mut ConsoleDelegate, p1, p2) },
        time_stamp: |p0, p1, p2| unsafe { ConsoleDelegate::time_stamp(p0 as *mut ConsoleDelegate, p1, p2) },
        destroy: ConsoleImpl::destroy,
        delete: |p0| unsafe {
            ConsoleImpl::destroy(p0);
            GarbageCollected::<ConsoleImpl>::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateConsoleTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateConsoleTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let console_impl = make_garbage_collected::<
            ConsoleImpl,
            MakeGarbageCollectedTraitInternalAllocationDispatcher<ConsoleImpl, { CanContainMixins::Yes as i32 }>,
            0,
        >(CppHeap::get_allocation_handle(Isolate::get_cpp_heap(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
        )));
        set_console_delegate(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            console_impl as *mut ConsoleDelegate,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_cancel_terminate),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            // setup console global.
            let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let name = String::new_from_utf8_literal_with_type::<8, 8>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"console\0"), NewStringType::Internalized);
            let console = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                Local::<Object>::arrow(&Context::get_extras_binding_object(Local::<Context>::arrow(
                    &raw const context,
                ))),
                context,
                Local::<Value>::from_local(name),
            ));
            Maybe::<bool>::from_just_mut(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(name),
                console,
            ));
        }
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"terminate(); console.log(); fail();".as_ptr()).is_empty(), c"TryRunJS(\"terminate(); console.log(); fail();\").IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(
            Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"isolate()->IsExecutionTerminating()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_console_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateConsoleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateConsole".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    764,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                764,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                764,
            ),
            UniquePtrThreadTerminationTestTerminateConsoleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateConsoleTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateConsoleTest>::new_thread_termination_test_terminate_console_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateConsoleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_CONSOLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateConsoleTestVtable {
        destroy: ThreadTerminationTestTerminateConsoleTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateConsoleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateConsoleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminationClearArrayJoinStackTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminationClearArrayJoinStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global_template = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_no_call),
        );
        {
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            rt::object!(context_scope = ContextScope::construct(context));
            {
                rt::object!(
                    try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var error = false;var a = [{toString(){if(error)loop()}}];function Join(){ return a.join();}; %PrepareFunctionForOptimization(Join);Join();%OptimizeFunctionOnNextCall(Join);error = true;Join();".as_ptr());
                check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
                check!(
                    Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"isolate()->IsExecutionTerminating()"
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"1".as_ptr())), c"RunJS(\"a[0] = 1; Join();\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"a[0] = 1; Join();".as_ptr()));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            814,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            rt::object!(context_scope = ContextScope::construct(context));
            {
                rt::object!(
                    try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var a = [{toString(){loop()}}];function Join(){ return a.join();}; Join();".as_ptr());
                check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
                check!(
                    Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"isolate()->IsExecutionTerminating()"
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"1".as_ptr())), c"RunJS(\"a[0] = 1; Join();\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"a[0] = 1; Join();".as_ptr()));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            828,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let console_impl = make_garbage_collected::<
                ConsoleImpl,
                MakeGarbageCollectedTraitInternalAllocationDispatcher<ConsoleImpl, { CanContainMixins::Yes as i32 }>,
                0,
            >(CppHeap::get_allocation_handle(
                Isolate::get_cpp_heap(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )),
            ));
            set_console_delegate(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), console_impl as *mut ConsoleDelegate);
            let _middle_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            )));
            let context = Context::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), std::ptr::null_mut::<ExtensionConfiguration>(), MaybeLocal::<ObjectTemplate>::from_local(global_template), MaybeLocal::<Value>::new(), DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()), std::ptr::null_mut::<MicrotaskQueue>(), DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()), DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()));
            rt::object!(context_scope = ContextScope::construct(context));
            {
                // setup console global.
                let _inner_scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                )));
                let name = String::new_from_utf8_literal_with_type::<8, 8>(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), rt::literal(b"console\0"), NewStringType::Internalized);
                let console = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
                    Local::<Object>::arrow(&Context::get_extras_binding_object(Local::<Context>::arrow(
                        &raw const context,
                    ))),
                    context,
                    Local::<Value>::from_local(name),
                ));
                Maybe::<bool>::from_just_mut(&mut Object::set(
                    Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                    context,
                    Local::<Value>::from_local(name),
                    console,
                ));
            }
            check!(
                !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"!isolate()->IsExecutionTerminating()"
            );
            {
                rt::object!(
                    try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    ))
                );
                check!(
                    !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"!isolate()->IsExecutionTerminating()"
                );
                check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"var a = [{toString(){terminate();console.log();fail()}}];function Join() {return a.join();}Join();".as_ptr()).is_empty(), c"TryRunJS(\"var a = [{toString(){terminate();console.log();fail()}}];\" \"function Join() {return a.join();}\" \"Join();\") .IsEmpty()");
                check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
                check!(
                    Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"isolate()->IsExecutionTerminating()"
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP>::call::<Local<Value>, IsStringMatcherP, 0, ()>(&raw mut gtest_ar, &make_predicate_formatter_from_matcher_2::<IsStringMatcherP>(is_string(c"1".as_ptr())), c"RunJS(\"a[0] = 1; Join();\")".as_ptr(), &WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"a[0] = 1; Join();".as_ptr()));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            858,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_termination_clear_array_join_stack_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminationClearArrayJoinStackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminationClearArrayJoinStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    792,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                792,
            ),
            UniquePtrThreadTerminationTestTerminationClearArrayJoinStackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminationClearArrayJoinStackTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminationClearArrayJoinStackTest>::new_thread_termination_test_termination_clear_array_join_stack_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminationClearArrayJoinStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATION_CLEAR_ARRAY_JOIN_STACK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminationClearArrayJoinStackTestVtable {
        destroy: ThreadTerminationTestTerminationClearArrayJoinStackTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminationClearArrayJoinStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminationClearArrayJoinStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorSleeperThread {
    pub base: Thread,
    pub isolate: *mut Isolate,
    pub sleep_ms: i32,
}

impl TerminatorSleeperThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, sleep_ms: i32) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"TerminatorSlepperThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TERMINATOR_SLEEPER_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).sleep_ms = sleep_ms;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        OS::sleep(TimeDelta::from_milliseconds((*this).sleep_ms as isize));
        Isolate::terminate_execution((*this).isolate);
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
    unsafe fn destroy(this: *mut TerminatorSleeperThread) { TerminatorSleeperThread::destroy(this) }
}

pub static TERMINATOR_SLEEPER_THREAD_VTABLE: rt::Const<(rt::VTable<TerminatorSleeperThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminatorSleeperThreadVtable {
            destroy: TerminatorSleeperThread::destroy,
            delete: |p0| unsafe {
                TerminatorSleeperThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TerminatorSleeperThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateRegExpTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateRegExpTest {
    pub unsafe fn test_body(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
        // We want to be stuck regexp execution, so no fallback to linear-time
        // engine.
        // TODO(mbid,v8:10765): Find a way to test interrupt support of the
        // experimental engine.
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).enable_experimental_regexp_engine_on_excessive_backtracks,
            false,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_cancel_terminate),
        );
        let context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::object!(
            try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        check!(
            !WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(
                this as *mut WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
                c"var re = /(x+)+y$/; re.test('x');".as_ptr()
            )
            .base
            .base
            .is_empty(),
            c"!RunJS(\"var re = /(x+)+y$/; re.test('x');\").IsEmpty()"
        );
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::object!(terminator = TerminatorSleeperThread::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), 100));
        check!(Thread::start(terminator as *mut Thread), c"terminator.Start()");
        check!(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::try_run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"re.test('xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'); fail();".as_ptr()).is_empty(), c"TryRunJS(\"re.test('xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'); fail();\") .IsEmpty()");
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
        check!(
            Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"isolate()->IsExecutionTerminating()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_regexp_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateRegExpTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateRegExp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    878,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                878,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                878,
            ),
            UniquePtrThreadTerminationTestTerminateRegExpTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateRegExpTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateRegExpTest>::new_thread_termination_test_terminate_regexp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateRegExpTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_REGEXP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateRegExpTestVtable {
        destroy: ThreadTerminationTestTerminateRegExpTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateRegExpTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateRegExpTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateInMicrotaskTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateInMicrotaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            locker = Locker::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        Isolate::set_microtasks_policy(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            MicrotasksPolicy::Explicit,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_cancel_terminate),
        );
        let context1 = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context2 = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::object!(context_scope = ContextScope::construct(context1));
                check!(
                    !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"!isolate()->IsExecutionTerminating()"
                );
                check!(!WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::run_js(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, c"Promise.resolve().then(function() {terminate(); loop(); fail();})".as_ptr()).base.base.is_empty(), c"!RunJS(\"Promise.resolve().then(function() {\" \"terminate(); loop(); fail();})\") .IsEmpty()");
                check!(!TryCatch::has_caught(try_catch), c"!try_catch.HasCaught()");
            }
            {
                rt::object!(context_scope = ContextScope::construct(context2));
                check!(
                    Local::<Context>::eq::<Context>(
                        &raw const context2,
                        &Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"context2 == isolate()->GetCurrentContext()"
                );
                check!(
                    Local::<Context>::eq::<Context>(
                        &raw const context2,
                        &Isolate::get_entered_or_microtask_context(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"context2 == isolate()->GetEnteredOrMicrotaskContext()"
                );
                check!(
                    !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"!isolate()->IsExecutionTerminating()"
                );
                Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >,
                ));
                check!(
                    Local::<Context>::eq::<Context>(
                        &raw const context2,
                        &Isolate::get_current_context(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"context2 == isolate()->GetCurrentContext()"
                );
                check!(
                    Local::<Context>::eq::<Context>(
                        &raw const context2,
                        &Isolate::get_entered_or_microtask_context(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"context2 == isolate()->GetEnteredOrMicrotaskContext()"
                );
                check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
                check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
                // Any further exectutions in this TryCatch scope would fail.
                check!(
                    Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"isolate()->IsExecutionTerminating()"
                );
                check!(
                    !StackGuard::check_terminate_execution(
                        isolate::Isolate::stack_guard(WithIsolateScopeMixinVtable::<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >
                        ))
                    ),
                    c"!i_isolate()->stack_guard()->CheckTerminateExecution()"
                );
            }
        }
        check!(
            !StackGuard::check_terminate_execution(isolate::Isolate::stack_guard(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::i_isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))),
            c"!i_isolate()->stack_guard()->CheckTerminateExecution()"
        );
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_in_microtask_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateInMicrotaskTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateInMicrotask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    905,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                905,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                905,
            ),
            UniquePtrThreadTerminationTestTerminateInMicrotaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateInMicrotaskTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateInMicrotaskTest>::new_thread_termination_test_terminate_in_microtask_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateInMicrotaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_IN_MICROTASK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateInMicrotaskTestVtable {
        destroy: ThreadTerminationTestTerminateInMicrotaskTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateInMicrotaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateInMicrotaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn termination_microtask(data: Local<Data>) {
    let isolate = Isolate::get_current();
    // Make sure the C++ microtask executes code it the right context.
    check!(Isolate::get_current_context(isolate).base.base.is_empty(), c"isolate->GetCurrentContext().IsEmpty()");
    let context = *(External::value(Local::<External>::arrow(&data.as_external()), EXTERNAL_POINTER_TYPE_TAG_DEFAULT)
        as *mut Local<Context>);
    Isolate::terminate_execution(isolate);
    rt::object!(context_scope = ContextScope::construct(context));
    compile_run_context(context, rt::EMPTY.as_ptr());
}

pub unsafe fn termination_microtask_plain(p0: usize) { termination_microtask(rt::same_bytes(p0)) }

pub unsafe fn unreachable_microtask(data: Local<Data>) { unreachable!() }

pub unsafe fn unreachable_microtask_plain(p0: usize) { unreachable_microtask(rt::same_bytes(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTestTerminateInApiMicrotaskTest {
    pub base: ThreadTerminationTest,
}

impl ThreadTerminationTestTerminateInApiMicrotaskTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            locker = Locker::construct(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            ))
        );
        Isolate::set_microtasks_policy(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            MicrotasksPolicy::Explicit,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixinVtable::<
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
        >::isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >,
        )));
        let global = ThreadTerminationTest::create_global_template(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            Some(terminate_current_thread),
            Some(do_loop_cancel_terminate),
        );
        let mut context = Context::make(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::from_local(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::object!(
                try_catch = TryCatch::construct(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                ))
            );
            {
                rt::object!(context_scope = ContextScope::construct(context));
                check!(
                    !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >::isolate(
                        this as *const WithIsolateScopeMixinVtable<
                            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                        >
                    )),
                    c"!isolate()->IsExecutionTerminating()"
                );
                let microtask_queue = Context::get_microtask_queue(Local::<Context>::arrow(&raw const context));
                microtask_queue::MicrotaskQueue::enqueue_microtask_isolate_fn_data(microtask_queue as *mut microtask_queue::MicrotaskQueue, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(termination_microtask_plain), Local::<Data>::from_local_external(External::make(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), &raw mut context as *mut rt::c_void, EXTERNAL_POINTER_TYPE_TAG_DEFAULT)));
                microtask_queue::MicrotaskQueue::enqueue_microtask_isolate_fn_data(microtask_queue as *mut microtask_queue::MicrotaskQueue, WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), Some(unreachable_microtask_plain), Local::<Data>::from_local_primitive(undefined(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>))));
            }
            // Trigger microtask checkpoint without active context.
            Isolate::perform_microtask_checkpoint(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >,
            ));
            check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
            check!(TryCatch::has_terminated(try_catch), c"try_catch.HasTerminated()");
            check!(
                Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >::isolate(
                    this as *const WithIsolateScopeMixinVtable<
                        WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                    >
                )),
                c"isolate()->IsExecutionTerminating()"
            );
        }
        check!(
            !Isolate::is_execution_terminating(WithIsolateScopeMixinVtable::<
                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            >::isolate(
                this as *const WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                >
            )),
            c"!isolate()->IsExecutionTerminating()"
        );
    }
}

pub static THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_thread_termination_test_terminate_in_api_microtask_test_test_info() {
    *THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadTerminationTestTerminateInApiMicrotaskTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TerminateInApiMicrotask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    955,
                );
                t_2.live()
            },
            get_type_id_thread_termination_test(),
            SuiteApiResolver::<ThreadTerminationTest>::get_set_up_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                955,
            ),
            UniquePtrThreadTerminationTestTerminateInApiMicrotaskTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadTerminationTestTerminateInApiMicrotaskTest>>(TestFactoryImplVtable::<ThreadTerminationTestTerminateInApiMicrotaskTest>::new_thread_termination_test_terminate_in_api_microtask_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTestTerminateInApiMicrotaskTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadTerminationTest::construct(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const THREAD_TERMINATION_TEST_TERMINATE_IN_API_MICROTASK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadTerminationTest::destroy(this as *mut ThreadTerminationTest); }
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
    type_info: std::ptr::null(),
    slots: ThreadTerminationTestTerminateInApiMicrotaskTestVtable {
        destroy: ThreadTerminationTestTerminateInApiMicrotaskTest::destroy,
        delete: |p0| unsafe {
            ThreadTerminationTestTerminateInApiMicrotaskTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ThreadTerminationTestTerminateInApiMicrotaskTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
