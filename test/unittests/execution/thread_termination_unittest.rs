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

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_data::Data;
use crate::include::v8_exception::{Exception, TryCatch};
use crate::include::v8_external::{External, kExternalPointerTypeTagDefault};
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::Locker;
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask::microtasks_policy;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{None_, Object, side_effect_type};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{BigInt, Integer, Name, Primitive, String_, Undefined, new_string_type};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, Template, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_c9b9_bb18c772bea7c9b9, __Cr_unique_ptr_d127_4d127, make_unique_T_712, unique_ptr_0bf0,
    unique_ptr_153c, unique_ptr_15db, unique_ptr_24ee, unique_ptr_26b0, unique_ptr_2953, unique_ptr_3443,
    unique_ptr_492f, unique_ptr_865f, unique_ptr_8b61, unique_ptr_8bb0, unique_ptr_8ffc, unique_ptr_ab9a,
    unique_ptr_b9fd, unique_ptr_bb41, unique_ptr_bf72, unique_ptr_c52a, unique_ptr_cdc6, unique_ptr_e641,
    unique_ptr_ea86, unique_ptr_f6d1, unique_ptr_fc78,
};
use crate::lib::string::string;
use crate::src::api::api::{Utils, ValidateCallbackInfo_Value};
use crate::src::base::logging::{CmpGTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::debug::debug_interface::{GetBigIntDescription, GetBigIntStringValue, SetConsoleDelegate};
use crate::src::debug::interface_types::{ConsoleCallArguments, ConsoleContext, ConsoleDelegate};
use crate::src::execution::execution::{Execution, execution_message_handling};
use crate::src::execution::interrupts_scope::PostponeInterruptsScope;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::js_objects::JSReceiver;
use crate::test_::unittests::api::api_test_utils::CompileRun_Local_Context;
use crate::test_::unittests::copies::include::cppgc::allocation::MakeGarbageCollected_ConsoleImpl;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ThreadTerminationTest;
use crate::test_::unittests::test_utils::{WithIsolateMixin_TestWithPlatform, WithIsolateScopeMixin};
use crate::testing::gmock_support::{IsStringMatcherP_const_i8_ptr, IsString_const_i8_ptr};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

pub static semaphore: rt::Global<*mut Semaphore> = rt::Global::new(std::ptr::null_mut::<Semaphore>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorThread {
    pub base: Thread,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorThread_vtable {
    pub destroy: unsafe fn(*mut TerminatorThread),
    pub delete: unsafe fn(*mut TerminatorThread),
    pub Run: unsafe fn(*mut TerminatorThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TerminatorThread),
    pub Dispatch: unsafe fn(*mut TerminatorThread),
}

impl rt::Destroy for TerminatorThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TerminatorThread) { TerminatorThread::dtor(this) }
}

pub static TerminatorThread_VTABLE: rt::Const<(rt::VTable<TerminatorThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TerminatorThread_vtable {
        destroy: TerminatorThread::dtor,
        delete: |p0| unsafe {
            TerminatorThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: TerminatorThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
    },
},));

impl TerminatorThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut crate::src::execution::isolate::Isolate) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"TerminatorThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TerminatorThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate as *mut Isolate;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Semaphore::Wait(*semaphore.p());
        // We need this because IsExecutionTerminating accesses the main pointer
        // cage base through ReadOnlyRoots::address_at.
        rt::check!(
            !Isolate::IsExecutionTerminating((*this).isolate_),
            V8_Fatal,
            c"!isolate_->IsExecutionTerminating()"
        );
        Isolate::TerminateExecution((*this).isolate_);
    }
}

pub unsafe fn Signal(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    Semaphore::Signal(*semaphore.p());
}

pub unsafe fn CompileRun(context: Local<Context>, source: Local<String_>) -> MaybeLocal<Value> {
    let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
        context,
        source,
        std::ptr::null_mut::<ScriptOrigin>(),
    ));
    Script::Run(Local::<Script>::op_arrow(&raw const script), context)
}

pub unsafe fn DoLoop(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(
        try_catch,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _try_catch = rt::guard(try_catch);
    rt::check!(
        !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let result = CompileRun_Local_Context(Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<{ FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex }>(info)), c"function f() {  var term = true;  try {    while(true) {      if (term) terminate();      term = false;    }    fail();  } catch(e) {    fail();  }}f()".as_ptr());
    rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::check!(
        Value::IsNull(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
        V8_Fatal,
        c"try_catch.Exception()->IsNull()"
    );
    rt::check!(TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"try_catch.Message().IsEmpty()");
    rt::check!(!TryCatch::CanContinue(try_catch), V8_Fatal, c"!try_catch.CanContinue()");
    rt::check!(
        Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

pub unsafe fn Fail(info: *const FunctionCallbackInfo<Value>) { rt::fatal!(V8_Fatal, c"unreachable code") }

pub unsafe fn Loop(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::check!(
        !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let result = CompileRun_Local_Context(
        Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        c"try { doloop(); fail(); } catch(e) { fail(); }".as_ptr(),
    );
    rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    rt::check!(
        Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

pub unsafe fn TerminateCurrentThread(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::check!(
        !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest),
    pub delete: unsafe fn(*mut ThreadTerminationTest),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest),
    pub Setup: unsafe fn(*mut ThreadTerminationTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_VTABLE: rt::Const<(rt::VTable<ThreadTerminationTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadTerminationTest_vtable {
            destroy: ThreadTerminationTest::dtor,
            delete: |p0| unsafe {
                ThreadTerminationTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadTerminationTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_ctor_2cb12(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
        *(this as *mut *const rt::Table) = &raw const ThreadTerminationTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::v8_dtor_a815d(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        );
    }

    #[inline]
    pub unsafe fn TestTerminatingFromOtherThread(this: *mut Self, source: *const i8) {
        let p_1 = rt::operator_new(size_of::<Semaphore>()) as *mut Semaphore;
        Semaphore::ctor(p_1, 0);
        *semaphore.p() = p_1;
        rt::local!(thread, TerminatorThread);
        TerminatorThread::ctor(
            thread,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = Self::CreateGlobalTemplate(
            this,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Signal),
            Some(DoLoop),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
        Thread::Join(thread as *mut Thread);
        let p_2 = *semaphore.p();
        if !p_2.is_null() {
            Semaphore::dtor(p_2);
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        *semaphore.p() = std::ptr::null_mut::<Semaphore>();
    }

    #[inline]
    pub unsafe fn TestTerminatingFromCurrentThread(this: *mut Self, source: *const i8) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = Self::CreateGlobalTemplate(
            this,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoop),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        let result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            source,
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    }

    #[inline]
    pub unsafe fn CreateGlobalTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        terminate: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
        doloop: Option<unsafe fn(*const FunctionCallbackInfo<Value>)>,
    ) -> Local<ObjectTemplate> {
        let global = ObjectTemplate::New(isolate, Local::<FunctionTemplate>::new());
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"terminate".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                terminate,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"fail".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Fail),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"loop".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(Loop),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"doloop".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                doloop,
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        global
    }
}

pub unsafe fn DoLoopNoCall(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(
        try_catch,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _try_catch = rt::guard(try_catch);
    rt::check!(
        !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let result = CompileRun_Local_Context(
        Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        c"var term = true;while(true) {  if (term) terminate();  term = false;}".as_ptr(),
    );
    rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::check!(
        Value::IsNull(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
        V8_Fatal,
        c"try_catch.Exception()->IsNull()"
    );
    rt::check!(TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"try_catch.Message().IsEmpty()");
    rt::check!(!TryCatch::CanContinue(try_catch), V8_Fatal, c"!try_catch.CanContinue()");
    rt::check!(
        Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

/// Test that a single thread of JavaScript execution can terminate
/// itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_vtable {
        destroy: ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoop),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        // Run a loop that will be infinite if thread termination does not work.
        let mut result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr(),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
        // Test that we can run the code again after thread termination.
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr(),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can terminate
        // itself.
    }
}

pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_test_info_() {
    *ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ab9a);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateOnlyV8ThreadFromThreadItself".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                191,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                191,
            ),
            unique_ptr_ab9a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test,
                >::internal_new_4a5df());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItself_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

/// Test that a single thread of JavaScript execution can terminate
/// itself in a loop that performs no calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_vtable {
        destroy: ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopNoCall),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        // Run a loop that will be infinite if thread termination does not work.
        let mut result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            *ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_TestBody_source.p(),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        // Test that we can run the code again after thread termination.
        result = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            *ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_TestBody_source.p(),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can terminate
        // itself in a loop that performs no calls.
    }
}

pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_test_info_() {
    *ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8ffc);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateOnlyV8ThreadFromThreadItselfNoLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                210,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                210,
            ),
            unique_ptr_8ffc::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test,
                >::internal_new_d3ffc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

/// Run a loop that will be infinite if thread termination does not work.
pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromThreadItselfNoLoop_Test_TestBody_source: rt::Global<
    *const i8,
> = rt::Global::new(c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr());

/// Test that a single thread of JavaScript execution can be terminated
/// from the side by another thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_vtable {
        destroy: ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Run a loop that will be infinite if thread termination does not work.
        ThreadTerminationTest::TestTerminatingFromOtherThread(
            this as *mut ThreadTerminationTest,
            c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can be terminated
        // from the side by another thread.
    }
}

pub static ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_test_info_() {
    *ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_153c);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateOnlyV8ThreadFromOtherThread".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                229,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                229,
            ),
            unique_ptr_153c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test,
                >::internal_new_f49f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateOnlyV8ThreadFromOtherThread_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

/// Test that execution can be terminated from within JSON.stringify.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateJsonStringify_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateJsonStringify_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateJsonStringify_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateJsonStringify_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateJsonStringify_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateJsonStringify_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateJsonStringify_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateJsonStringify_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateJsonStringify_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateJsonStringify_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateJsonStringify_Test_vtable {
        destroy: ThreadTerminationTest_TerminateJsonStringify_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateJsonStringify_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateJsonStringify_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateJsonStringify_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ThreadTerminationTest::TestTerminatingFromCurrentThread(
            this as *mut ThreadTerminationTest,
            c"var x = [];x[2**31]=1;terminate();JSON.stringify(x);fail();".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateJsonStringify_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that execution can be terminated from within JSON.stringify.
    }
}

pub static ThreadTerminationTest_TerminateJsonStringify_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateJsonStringify_Test_test_info_() {
    *ThreadTerminationTest_TerminateJsonStringify_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_24ee);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateJsonStringify".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                236,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                236,
            ),
            unique_ptr_24ee::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateJsonStringify_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateJsonStringify_Test>::internal_new_f70a2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateJsonStringify_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntMultiplication_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntMultiplication_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntMultiplication_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntMultiplication_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntMultiplication_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntMultiplication_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntMultiplication_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateBigIntMultiplication_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateBigIntMultiplication_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateBigIntMultiplication_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateBigIntMultiplication_Test_vtable {
        destroy: ThreadTerminationTest_TerminateBigIntMultiplication_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateBigIntMultiplication_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateBigIntMultiplication_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateBigIntMultiplication_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ThreadTerminationTest::TestTerminatingFromCurrentThread(
            this as *mut ThreadTerminationTest,
            c"terminate();var a = 5n ** 555555n;var b = 3n ** 3333333n;a * b;fail();".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateBigIntMultiplication_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateBigIntMultiplication_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateBigIntMultiplication_Test_test_info_() {
    *ThreadTerminationTest_TerminateBigIntMultiplication_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_492f);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateBigIntMultiplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                245,
            ),
            unique_ptr_492f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateBigIntMultiplication_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateBigIntMultiplication_Test>::internal_new_15187(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateBigIntMultiplication_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_vtable {
        destroy: ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        ThreadTerminationTest::TestTerminatingFromCurrentThread(this as *mut ThreadTerminationTest, c"function foo(a, b) { return a * b; }%PrepareFunctionForOptimization(foo);foo(1n, 2n);foo(1n, 2n);%OptimizeFunctionOnNextCall(foo);foo(1n, 2n);var a = 5n ** 555555n;var b = 3n ** 3333333n;terminate();foo(a, b);fail();".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_test_info_() {
    *ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9fd);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateOptimizedBigIntMultiplication".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                254,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                254,
            ),
            unique_ptr_b9fd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test,
                >::internal_new_e18ad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateOptimizedBigIntMultiplication_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntDivision_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntDivision_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntDivision_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntDivision_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntDivision_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntDivision_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntDivision_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateBigIntDivision_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateBigIntDivision_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateBigIntDivision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateBigIntDivision_Test_vtable {
        destroy: ThreadTerminationTest_TerminateBigIntDivision_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateBigIntDivision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateBigIntDivision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateBigIntDivision_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ThreadTerminationTest::TestTerminatingFromCurrentThread(
            this as *mut ThreadTerminationTest,
            c"var a = 2n ** 2222222n;var b = 3n ** 333333n;terminate();a / b;fail();".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateBigIntDivision_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateBigIntDivision_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateBigIntDivision_Test_test_info_() {
    *ThreadTerminationTest_TerminateBigIntDivision_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bf0);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateBigIntDivision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                270,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                270,
            ),
            unique_ptr_0bf0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateBigIntDivision_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateBigIntDivision_Test>::internal_new_fd64e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateBigIntDivision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_vtable {
        destroy: ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        ThreadTerminationTest::TestTerminatingFromCurrentThread(this as *mut ThreadTerminationTest, c"function foo(a, b) { return a / b; }%PrepareFunctionForOptimization(foo);foo(3n, 2n);foo(3n, 2n);%OptimizeFunctionOnNextCall(foo);foo(3n, 2n);var a = 2n ** 2222222n;var b = 3n ** 333333n;terminate();foo(a, b);fail();".as_ptr());
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_test_info_() {
    *ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cdc6);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateOptimizedBigIntDivision".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                279,
            ),
            unique_ptr_cdc6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test,
                >::internal_new_b3b94());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateOptimizedBigIntDivision_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntToString_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntToString_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntToString_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntToString_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntToString_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntToString_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntToString_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateBigIntToString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateBigIntToString_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateBigIntToString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateBigIntToString_Test_vtable {
        destroy: ThreadTerminationTest_TerminateBigIntToString_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateBigIntToString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateBigIntToString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateBigIntToString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ThreadTerminationTest::TestTerminatingFromCurrentThread(
            this as *mut ThreadTerminationTest,
            c"var a = 2n ** 2222222n;terminate();a.toString();fail();".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateBigIntToString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateBigIntToString_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateBigIntToString_Test_test_info_() {
    *ThreadTerminationTest_TerminateBigIntToString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2953);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateBigIntToString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                295,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                295,
            ),
            unique_ptr_2953::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateBigIntToString_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateBigIntToString_Test>::internal_new_ae4fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateBigIntToString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntFromString_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateBigIntFromString_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntFromString_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntFromString_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntFromString_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntFromString_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateBigIntFromString_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateBigIntFromString_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateBigIntFromString_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateBigIntFromString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateBigIntFromString_Test_vtable {
        destroy: ThreadTerminationTest_TerminateBigIntFromString_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateBigIntFromString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateBigIntFromString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateBigIntFromString_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        ThreadTerminationTest::TestTerminatingFromCurrentThread(
            this as *mut ThreadTerminationTest,
            c"var a = '12344567890'.repeat(100000);\nterminate();\nBigInt(a);\nfail();\n".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateBigIntFromString_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateBigIntFromString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateBigIntFromString_Test_test_info_() {
    *ThreadTerminationTest_TerminateBigIntFromString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb41);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateBigIntFromString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_bb41::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateBigIntFromString_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateBigIntFromString_Test>::internal_new_1d62d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateBigIntFromString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateGetBigIntDescription_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateGetBigIntDescription_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntDescription_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntDescription_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntDescription_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntDescription_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntDescription_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateGetBigIntDescription_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateGetBigIntDescription_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateGetBigIntDescription_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateGetBigIntDescription_Test_vtable {
        destroy: ThreadTerminationTest_TerminateGetBigIntDescription_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateGetBigIntDescription_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateGetBigIntDescription_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateGetBigIntDescription_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let mut val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1n << (64n * 20000n)".as_ptr(),
        );
        rt::check!(Value::IsBigInt(Local::<Value>::op_arrow(&raw const val)), V8_Fatal, c"val->IsBigInt()");
        let mut bigint = val.v8_As_const_432_fa655::<BigInt>();
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        Isolate::TerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let mut desc = GetBigIntDescription(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            bigint,
        );
        rt::check!(!desc.base.base.IsEmpty(), V8_Fatal, c"!desc.IsEmpty()");
        let _cmp = CmpGTImpl_i32_i32(String_::Length(Local::<String_>::op_arrow(&raw const desc)), 0);
        rt::check!(_cmp, V8_Fatal, c"desc->Length() > 0");
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        // Subsequent JS execution must be terminated, proving termination was
        // preserved.
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"1 + 1".as_ptr(),
            );
            rt::check!(res.IsEmpty(), V8_Fatal, c"res.IsEmpty()");
            rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        }
        // Cancel termination for cleanup and value verification.
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        // Verify that the description matches the BigInt value.
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"bigint".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<BigInt>(bigint),
        )
        .Check();
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"desc".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(desc),
        )
        .Check();
        let mut check = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"desc === '0x' + bigint.toString(16) + 'n'".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const check)), V8_Fatal, c"check->IsTrue()");
        let mut parsed = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"BigInt(desc.slice(0, -1)) === bigint".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const parsed)), V8_Fatal, c"parsed->IsTrue()");
        val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"-(1n << (64n * 20000n))".as_ptr(),
        );
        rt::check!(Value::IsBigInt(Local::<Value>::op_arrow(&raw const val)), V8_Fatal, c"val->IsBigInt()");
        bigint = val.v8_As_const_432_fa655::<BigInt>();
        Isolate::TerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        desc = GetBigIntDescription(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            bigint,
        );
        rt::check!(!desc.base.base.IsEmpty(), V8_Fatal, c"!desc.IsEmpty()");
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"bigint".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<BigInt>(bigint),
        )
        .Check();
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"desc".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(desc),
        )
        .Check();
        check = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"desc === '-0x' + (-bigint).toString(16) + 'n'".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const check)), V8_Fatal, c"check->IsTrue()");
        parsed = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"-BigInt(desc.slice(1, -1)) === bigint".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const parsed)), V8_Fatal, c"parsed->IsTrue()");
        // When an external TryCatch is active during an interrupted
        // GetBigIntDescription call, it should not be left in a terminated state,
        // while subsequent JS execution should still terminate.
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch_2 = rt::guard(try_catch);
            Isolate::TerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
            desc = GetBigIntDescription(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                bigint,
            );
            rt::check!(!desc.base.base.IsEmpty(), V8_Fatal, c"!desc.IsEmpty()");
            rt::check!(
                !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                    WithIsolateMixin_TestWithPlatform,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"!i_isolate()->has_exception()"
            );
            rt::check!(!TryCatch::HasTerminated(try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
            rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
            rt::check!(TryCatch::CanContinue(try_catch), V8_Fatal, c"try_catch.CanContinue()");
            let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"1 + 1".as_ptr(),
            );
            rt::check!(res.IsEmpty(), V8_Fatal, c"res.IsEmpty()");
            rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
            TryCatch::Reset(try_catch);
            Isolate::CancelTerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateGetBigIntDescription_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateGetBigIntDescription_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateGetBigIntDescription_Test_test_info_() {
    *ThreadTerminationTest_TerminateGetBigIntDescription_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d127_4d127);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateGetBigIntDescription".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                311,
            ),
            __Cr_unique_ptr_d127_4d127::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateGetBigIntDescription_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateGetBigIntDescription_Test>::internal_new_41b11(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateGetBigIntDescription_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateGetBigIntStringValue_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateGetBigIntStringValue_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntStringValue_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntStringValue_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntStringValue_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntStringValue_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateGetBigIntStringValue_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateGetBigIntStringValue_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateGetBigIntStringValue_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateGetBigIntStringValue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateGetBigIntStringValue_Test_vtable {
        destroy: ThreadTerminationTest_TerminateGetBigIntStringValue_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateGetBigIntStringValue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateGetBigIntStringValue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateGetBigIntStringValue_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let mut val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"1n << (64n * 20000n)".as_ptr(),
        );
        rt::check!(Value::IsBigInt(Local::<Value>::op_arrow(&raw const val)), V8_Fatal, c"val->IsBigInt()");
        let mut bigint = val.v8_As_const_432_fa655::<BigInt>();
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        Isolate::TerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let mut str_ = GetBigIntStringValue(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            bigint,
        );
        rt::check!(!str_.base.base.IsEmpty(), V8_Fatal, c"!str.IsEmpty()");
        let _cmp = CmpGTImpl_i32_i32(String_::Length(Local::<String_>::op_arrow(&raw const str_)), 0);
        rt::check!(_cmp, V8_Fatal, c"str->Length() > 0");
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        // Subsequent JS execution must be terminated, proving termination was
        // preserved.
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            let res = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"1 + 1".as_ptr(),
            );
            rt::check!(res.IsEmpty(), V8_Fatal, c"res.IsEmpty()");
            rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        }
        // Cancel termination for cleanup and value verification.
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        // Verify that the string value matches the BigInt value.
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"bigint".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<BigInt>(bigint),
        )
        .Check();
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"str".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(str_),
        )
        .Check();
        let mut check = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"str === '0x' + bigint.toString(16)".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const check)), V8_Fatal, c"check->IsTrue()");
        let mut parsed = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"BigInt(str) === bigint".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const parsed)), V8_Fatal, c"parsed->IsTrue()");
        val = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"-(1n << (64n * 20000n))".as_ptr(),
        );
        rt::check!(Value::IsBigInt(Local::<Value>::op_arrow(&raw const val)), V8_Fatal, c"val->IsBigInt()");
        bigint = val.v8_As_const_432_fa655::<BigInt>();
        Isolate::TerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        str_ = GetBigIntStringValue(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            bigint,
        );
        rt::check!(!str_.base.base.IsEmpty(), V8_Fatal, c"!str.IsEmpty()");
        rt::check!(
            !crate::src::execution::isolate::Isolate::has_exception(WithIsolateScopeMixin::<
                WithIsolateMixin_TestWithPlatform,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!i_isolate()->has_exception()"
        );
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"bigint".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<BigInt>(bigint),
        )
        .Check();
        Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
            context,
            Local::<Value>::new_T_373::<String_>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"str".as_ptr(),
                ),
            ),
            Local::<Value>::new_T_373::<String_>(str_),
        )
        .Check();
        check = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"str === '-0x' + (-bigint).toString(16)".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const check)), V8_Fatal, c"check->IsTrue()");
        parsed = WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"-BigInt(str.slice(1)) === bigint".as_ptr(),
        );
        rt::check!(Value::IsTrue(Local::<Value>::op_arrow(&raw const parsed)), V8_Fatal, c"parsed->IsTrue()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateGetBigIntStringValue_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateGetBigIntStringValue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateGetBigIntStringValue_Test_test_info_() {
    *ThreadTerminationTest_TerminateGetBigIntStringValue_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fc78);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateGetBigIntStringValue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_fc78::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateGetBigIntStringValue_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateGetBigIntStringValue_Test>::internal_new_2dd53(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateGetBigIntStringValue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

pub unsafe fn LoopGetProperty(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(
        try_catch,
        FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info),
    );
    let _try_catch = rt::guard(try_catch);
    rt::check!(
        !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    // trigger stack check.
    let result = CompileRun_Local_Context(Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<{ FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex }>(info)), c"function f() {  try {    while(true) {      terminate_or_return_object().x;    }    fail();  } catch(e) {    (function() {})();    fail();  }}f()".as_ptr());
    rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::check!(
        Value::IsNull(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
        V8_Fatal,
        c"try_catch.Exception()->IsNull()"
    );
    rt::check!(TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"try_catch.Message().IsEmpty()");
    rt::check!(!TryCatch::CanContinue(try_catch), V8_Fatal, c"!try_catch.CanContinue()");
    rt::check!(
        Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

pub static call_count: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn TerminateOrReturnObject(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    *call_count.p() = (*call_count.p()).wrapping_add(1);
    if *call_count.p() == 10 {
        rt::check!(
            !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
            V8_Fatal,
            c"!info.GetIsolate()->IsExecutionTerminating()"
        );
        Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info));
        return;
    }
    let result = Object::New(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    let context = Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    let val = Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const result),
        context,
        Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"x".as_ptr(),
            new_string_type::kNormal,
            -1,
        ))),
        Local::<Value>::new_T_373::<Integer>(Integer::New(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            42,
        )),
    );
    rt::check!(Maybe::<bool>::v8_FromJust_const_fc48b(&raw const val), V8_Fatal, c"val.FromJust()");
    ReturnValue::<Value>::Set_T::<Object>(
        &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
        >(info),
        result,
    );
}

/// Test that we correctly handle termination exceptions if they are
/// triggered by the creation of error objects in connection with ICs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateLoadICException_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateLoadICException_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateLoadICException_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateLoadICException_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateLoadICException_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateLoadICException_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateLoadICException_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateLoadICException_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateLoadICException_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateLoadICException_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateLoadICException_Test_vtable {
        destroy: ThreadTerminationTest_TerminateLoadICException_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateLoadICException_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateLoadICException_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateLoadICException_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ObjectTemplate::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Local::<FunctionTemplate>::new(),
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"terminate_or_return_object".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(TerminateOrReturnObject),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"fail".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(Fail),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"loop".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(LoopGetProperty),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        // Run a loop that will be infinite if thread termination does not work.
        *call_count.p() = 0;
        let mut result = CompileRun_Local_Context(
            Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            *ThreadTerminationTest_TerminateLoadICException_Test_TestBody_source.p(),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
        // Test that we can run the code again after thread termination.
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        *call_count.p() = 0;
        result = CompileRun_Local_Context(
            Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            *ThreadTerminationTest_TerminateLoadICException_Test_TestBody_source.p(),
        );
        rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateLoadICException_Test_VTABLE.0.0.slots as *const rt::Table;
        // Test that we correctly handle termination exceptions if they are
        // triggered by the creation of error objects in connection with ICs.
    }
}

pub static ThreadTerminationTest_TerminateLoadICException_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateLoadICException_Test_test_info_() {
    *ThreadTerminationTest_TerminateLoadICException_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26b0);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateLoadICException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                487,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                487,
            ),
            unique_ptr_26b0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateLoadICException_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateLoadICException_Test>::internal_new_1fa7c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateLoadICException_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

/// Run a loop that will be infinite if thread termination does not work.
pub static ThreadTerminationTest_TerminateLoadICException_Test_TestBody_source: rt::Global<*const i8> =
    rt::Global::new(c"try { loop(); fail(); } catch(e) { fail(); }".as_ptr());

pub static reenter_script_1: rt::Global<Persistent<String_>> = rt::Global::zeroed();

pub unsafe fn start_reenter_script_1() {
    rt::at_exit!(reenter_script_1.p());
}

pub static reenter_script_2: rt::Global<Persistent<String_>> = rt::Global::zeroed();

pub unsafe fn start_reenter_script_2() {
    rt::at_exit!(reenter_script_2.p());
}

pub unsafe fn DoLoopCancelTerminate(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    rt::check!(!Isolate::IsExecutionTerminating(isolate), V8_Fatal, c"!isolate->IsExecutionTerminating()");
    let result = CompileRun_Local_Context(
        Isolate::GetCurrentContext(isolate),
        c"var term = true;while(true) {  if (term) terminate();  term = false;}fail();".as_ptr(),
    );
    rt::check!(result.IsEmpty(), V8_Fatal, c"result.IsEmpty()");
    rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
    rt::check!(
        Value::IsNull(Local::<Value>::op_arrow(&TryCatch::Exception(try_catch))),
        V8_Fatal,
        c"try_catch.Exception()->IsNull()"
    );
    rt::check!(TryCatch::Message(try_catch).base.base.IsEmpty(), V8_Fatal, c"try_catch.Message().IsEmpty()");
    rt::check!(!TryCatch::CanContinue(try_catch), V8_Fatal, c"!try_catch.CanContinue()");
    rt::check!(Isolate::IsExecutionTerminating(isolate), V8_Fatal, c"isolate->IsExecutionTerminating()");
    rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
    Isolate::CancelTerminateExecution(isolate);
    rt::check!(!Isolate::IsExecutionTerminating(isolate), V8_Fatal, c"!isolate->IsExecutionTerminating()");
}

/// Test that a single thread of JavaScript execution can terminate
/// itself and then resume execution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_vtable {
        destroy: ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopCancelTerminate),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        // Check that execution completed with correct return value.
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut CompileRun_Local_Context(
            Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
            c"try { doloop(); } catch(e) { fail(); } 'completed';".as_ptr(),
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
                Local::<Value>::op_arrow(&raw const result),
                Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"completed".as_ptr()
                    )
                )
            )),
            V8_Fatal,
            c"result->Equals(isolate()->GetCurrentContext(), NewString(\"completed\")) .FromJust()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // Test that a single thread of JavaScript execution can terminate
        // itself and then resume execution.
    }
}

pub static ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_test_info_() {
    *ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c52a);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateCancelTerminateFromThreadItself".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                539,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                539,
            ),
            unique_ptr_c52a::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test,
                >::internal_new_4012f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateCancelTerminateFromThreadItself_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

pub unsafe fn MicrotaskShouldNotRun(info: *const FunctionCallbackInfo<Value>) {
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn MicrotaskLoopForever(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Enqueue another should-not-run task to ensure we clean out the queue
    // when we terminate.
    let t_2 = Isolate::GetCurrentContext(isolate);
    let this_1 = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const t_2));
    crate::src::execution::microtask_queue::MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_Local_Function(
        this_1 as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
        isolate,
        MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            Isolate::GetCurrentContext(isolate),
            Some(MicrotaskShouldNotRun),
            Local::<Data>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        )),
    );
    CompileRun_Local_Context(Isolate::GetCurrentContext(isolate), c"terminate(); while (true) { }".as_ptr());
    rt::check!(Isolate::IsExecutionTerminating(isolate), V8_Fatal, c"isolate->IsExecutionTerminating()");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_vtable {
        destroy: ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<Semaphore>()) as *mut Semaphore;
        Semaphore::ctor(p_1, 0);
        *semaphore.p() = p_1;
        rt::local!(thread, TerminatorThread);
        TerminatorThread::ctor(
            thread,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _thread = rt::guard(thread);
        rt::check!(Thread::Start(thread as *mut Thread), V8_Fatal, c"thread.Start()");
        Isolate::SetMicrotasksPolicy(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            microtasks_policy::kExplicit,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(Signal),
            Some(DoLoop),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        let microtask_queue = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const context));
        crate::src::execution::microtask_queue::MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_Local_Function(
            microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
                context,
                Some(MicrotaskLoopForever),
                Local::<Data>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            )),
        );
        // The second task should never be run because we bail out if we're
        // terminating.
        crate::src::execution::microtask_queue::MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_Local_Function(
            microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
                context,
                Some(MicrotaskShouldNotRun),
                Local::<Data>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
            )),
        );
        Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        Isolate::CancelTerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        // Should not run MicrotaskShouldNotRun.
        Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        Thread::Join(thread as *mut Thread);
        let p_2 = *semaphore.p();
        if !p_2.is_null() {
            Semaphore::dtor(p_2);
            rt::operator_delete(p_2 as *mut rt::c_void);
        }
        *semaphore.p() = std::ptr::null_mut::<Semaphore>();
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_test_info_() {
    *ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bf72);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateFromOtherThreadWhileMicrotaskRunning".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                573,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                573,
            ),
            unique_ptr_bf72::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test,
                >::internal_new_41b0f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateFromOtherThreadWhileMicrotaskRunning_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

pub static callback_counter: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn CounterCallback(isolate: *mut Isolate, data: *mut rt::c_void) {
    *callback_counter.p() = (*callback_counter.p()).wrapping_add(1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_PostponeTerminateException_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_PostponeTerminateException_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_PostponeTerminateException_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_PostponeTerminateException_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_PostponeTerminateException_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_PostponeTerminateException_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_PostponeTerminateException_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_PostponeTerminateException_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_PostponeTerminateException_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_PostponeTerminateException_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_PostponeTerminateException_Test_vtable {
        destroy: ThreadTerminationTest_PostponeTerminateException_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_PostponeTerminateException_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_PostponeTerminateException_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_PostponeTerminateException_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoop),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        {
            // Postpone terminate execution interrupts.
            rt::local!(p1, PostponeInterruptsScope);
            PostponeInterruptsScope::ctor(
                p1,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                StackGuard::TERMINATE_EXECUTION,
            );
            let _p1 = rt::guard(p1);
            // API interrupts should still be triggered.
            Isolate::RequestInterrupt(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(CounterCallback),
                std::ptr::null_mut::<rt::c_void>(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_52daf(0, *callback_counter.p());
            rt::check!(_cmp, V8_Fatal, c"0 == callback_counter");
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                *ThreadTerminationTest_PostponeTerminateException_Test_TestBody_terminate_and_loop.p(),
            );
            rt::check!(!TryCatch::HasTerminated(try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *callback_counter.p());
            rt::check!(_cmp, V8_Fatal, c"1 == callback_counter");
            {
                // Postpone API interrupts as well.
                rt::local!(p2, PostponeInterruptsScope);
                PostponeInterruptsScope::ctor(
                    p2,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    StackGuard::API_INTERRUPT,
                );
                let _p2 = rt::guard(p2);
                // None of the two interrupts should trigger.
                Isolate::RequestInterrupt(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    Some(CounterCallback),
                    std::ptr::null_mut::<rt::c_void>(),
                );
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    *ThreadTerminationTest_PostponeTerminateException_Test_TestBody_terminate_and_loop.p(),
                );
                rt::check!(!TryCatch::HasTerminated(try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
                let _cmp = base_CmpEQImpl_T_T_424_52daf(1, *callback_counter.p());
                rt::check!(_cmp, V8_Fatal, c"1 == callback_counter");
            }
            // Now the previously requested API interrupt should trigger.
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                *ThreadTerminationTest_PostponeTerminateException_Test_TestBody_terminate_and_loop.p(),
            );
            rt::check!(!TryCatch::HasTerminated(try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(2, *callback_counter.p());
            rt::check!(_cmp, V8_Fatal, c"2 == callback_counter");
        }
        // Now the previously requested terminate execution interrupt should trigger.
        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            c"for (var i = 0; i < 10000; i++);".as_ptr(),
        );
        rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(2, *callback_counter.p());
        rt::check!(_cmp, V8_Fatal, c"2 == callback_counter");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_PostponeTerminateException_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_PostponeTerminateException_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_PostponeTerminateException_Test_test_info_() {
    *ThreadTerminationTest_PostponeTerminateException_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea86);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PostponeTerminateException".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                609,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                609,
            ),
            unique_ptr_ea86::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_PostponeTerminateException_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_PostponeTerminateException_Test>::internal_new_5ab3b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_PostponeTerminateException_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

pub static ThreadTerminationTest_PostponeTerminateException_Test_TestBody_terminate_and_loop: rt::Global<*const i8> =
    rt::Global::new(c"terminate(); for (var i = 0; i < 10000; i++);".as_ptr());

pub unsafe fn AssertFinishedCodeRun(isolate: *mut Isolate) {
    rt::local!(try_catch, TryCatch);
    TryCatch::ctor(try_catch, isolate);
    let _try_catch = rt::guard(try_catch);
    CompileRun_Local_Context(Isolate::GetCurrentContext(isolate), c"for (var i = 0; i < 10000; i++);".as_ptr());
    rt::check!(!TryCatch::HasTerminated(try_catch), V8_Fatal, c"!try_catch.HasTerminated()");
}

pub unsafe fn RequestTermianteAndCallAPI(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    Isolate::TerminateExecution(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
    AssertFinishedCodeRun(FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_ErrorObjectAfterTermination_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_ErrorObjectAfterTermination_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_ErrorObjectAfterTermination_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_ErrorObjectAfterTermination_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_ErrorObjectAfterTermination_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_ErrorObjectAfterTermination_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_ErrorObjectAfterTermination_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_ErrorObjectAfterTermination_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_ErrorObjectAfterTermination_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_ErrorObjectAfterTermination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_ErrorObjectAfterTermination_Test_vtable {
        destroy: ThreadTerminationTest_ErrorObjectAfterTermination_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_ErrorObjectAfterTermination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_ErrorObjectAfterTermination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_ErrorObjectAfterTermination_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        Isolate::TerminateExecution(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        ));
        let error = Exception::Error(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"error".as_ptr(),
            ),
            Local::<Value>::new(),
        );
        rt::check!(
            Value::IsNativeError(Local::<Value>::op_arrow(&raw const error)),
            V8_Fatal,
            c"error->IsNativeError()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_ErrorObjectAfterTermination_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_ErrorObjectAfterTermination_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_ErrorObjectAfterTermination_Test_test_info_() {
    *ThreadTerminationTest_ErrorObjectAfterTermination_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f6d1);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ErrorObjectAfterTermination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                665,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                665,
            ),
            unique_ptr_f6d1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_ErrorObjectAfterTermination_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_ErrorObjectAfterTermination_Test>::internal_new_62182(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_ErrorObjectAfterTermination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

pub unsafe fn InnerTryCallTerminate(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    rt::check!(
        !Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"!info.GetIsolate()->IsExecutionTerminating()"
    );
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let global = Context::Global(Local::<Context>::op_arrow(&Isolate::GetCurrentContext(isolate)));
    let loop_ = Local::<Function>::v8_Cast_T_416_d5435::<Value>(MaybeLocal::<Value>::ToLocalChecked(
        &mut Object::Get_Local_Context_Local_Value(
            Local::<Object>::op_arrow(&raw const global),
            Isolate::GetCurrentContext(isolate),
            Local::<Value>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"loop".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
        ),
    ));
    let mut exception = MaybeDirectHandle::<crate::src::objects::objects::Object>::new();
    let result = Execution::TryCall(
        isolate as *mut crate::src::execution::isolate::Isolate,
        DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSReceiver>(
            Utils::OpenDirectHandle_Function_ptr(Local::<Function>::op_deref(&raw const loop_), false),
        ),
        DirectHandle::<crate::src::objects::objects::Object>::new_T_669::<JSReceiver>(
            Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const global), false),
        ),
        base_Vector_d161b::<DirectHandle<crate::src::objects::objects::Object>>::new(),
        execution_message_handling::kReport,
        &raw mut exception,
    );
    rt::check!(result.is_null(), V8_Fatal, c"result.is_null()");
    rt::check!(exception.is_null(), V8_Fatal, c"exception.is_null()");
    // TryCall reschedules the termination exception.
    rt::check!(
        Isolate::IsExecutionTerminating(FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info)),
        V8_Fatal,
        c"info.GetIsolate()->IsExecutionTerminating()"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminationInInnerTryCall_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminationInInnerTryCall_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminationInInnerTryCall_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminationInInnerTryCall_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminationInInnerTryCall_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminationInInnerTryCall_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminationInInnerTryCall_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminationInInnerTryCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminationInInnerTryCall_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminationInInnerTryCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminationInInnerTryCall_Test_vtable {
        destroy: ThreadTerminationTest_TerminationInInnerTryCall_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminationInInnerTryCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminationInInnerTryCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminationInInnerTryCall_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global_template = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopNoCall),
        );
        Template::Set(
            Local::<ObjectTemplate>::op_arrow(&raw const global_template) as *mut Template,
            Local::<Name>::new_T_373::<String_>(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"inner_try_call_terminate".as_ptr(),
            )),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                Some(InnerTryCallTerminate),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"inner_try_call_terminate()".as_ptr(),
            );
            rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
            // Any further exectutions in this TryCatch scope would fail.
            rt::check!(
                Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"isolate()->IsExecutionTerminating()"
            );
        }
        // Leaving the TryCatch cleared the termination exception.
        let result = Value::Int32Value(
            Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"2 + 2".as_ptr(),
            )),
            Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, Maybe::<i32>::v8_FromJust_const_fc48b(&raw const result));
        rt::check!(_cmp, V8_Fatal, c"4 == result.FromJust()");
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminationInInnerTryCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminationInInnerTryCall_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminationInInnerTryCall_Test_test_info_() {
    *ThreadTerminationTest_TerminationInInnerTryCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_865f);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminationInInnerTryCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                695,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                695,
            ),
            unique_ptr_865f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminationInInnerTryCall_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminationInInnerTryCall_Test>::internal_new_2971c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminationInInnerTryCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateAndTryCall_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateAndTryCall_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateAndTryCall_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateAndTryCall_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateAndTryCall_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateAndTryCall_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateAndTryCall_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateAndTryCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateAndTryCall_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateAndTryCall_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateAndTryCall_Test_vtable {
        destroy: ThreadTerminationTest_TerminateAndTryCall_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateAndTryCall_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateAndTryCall_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateAndTryCall_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopCancelTerminate),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            rt::check!(
                !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"!isolate()->IsExecutionTerminating()"
            );
            // Terminate execution has been triggered inside TryCall, but re-requested
            // to trigger later.
            rt::check!(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"terminate(); reference_error();".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"terminate(); reference_error();\").IsEmpty()"
            );
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(
                !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"!isolate()->IsExecutionTerminating()"
            );
            let value = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )),
                Local::<Value>::new_T_373::<String_>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::NewString(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"terminate".as_ptr(),
                    ),
                ),
            ));
            rt::check!(Value::IsFunction(Local::<Value>::op_arrow(&raw const value)), V8_Fatal, c"value->IsFunction()");
            // Any further executions in this TryCatch scope fail.
            rt::check!(
                !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"!isolate()->IsExecutionTerminating()"
            );
            rt::check!(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"1 + 1".as_ptr()
                )
                .IsEmpty(),
                V8_Fatal,
                c"TryRunJS(\"1 + 1\").IsEmpty()"
            );
            rt::check!(
                Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"isolate()->IsExecutionTerminating()"
            );
        }
        // Leaving the TryCatch cleared the termination exception.
        let result = Value::Int32Value(
            Local::<Value>::op_arrow(&WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"2 + 2".as_ptr(),
            )),
            Isolate::GetCurrentContext(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            )),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(4, Maybe::<i32>::v8_FromJust_const_fc48b(&raw const result));
        rt::check!(_cmp, V8_Fatal, c"4 == result.FromJust()");
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateAndTryCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateAndTryCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateAndTryCall_Test_test_info_() {
    *ThreadTerminationTest_TerminateAndTryCall_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c9b9_bb18c772bea7c9b9);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateAndTryCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                717,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                717,
            ),
            __Cr_unique_ptr_c9b9_bb18c772bea7c9b9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateAndTryCall_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateAndTryCall_Test>::internal_new_90119(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateAndTryCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleImpl_vtable {
    pub Trace: unsafe fn(*const ConsoleImpl, *mut Visitor),
    pub Debug: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Error: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Info: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Log: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Warn: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Dir: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub DirXml: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Table: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Trace_2: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Group: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupCollapsed: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub GroupEnd: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Clear: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Count: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub CountReset: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Assert: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Profile: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub ProfileEnd: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub Time: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeLog: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeEnd: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub TimeStamp: unsafe fn(*mut ConsoleImpl, *const ConsoleCallArguments, *const ConsoleContext),
    pub destroy: unsafe fn(*mut ConsoleImpl),
    pub delete: unsafe fn(*mut ConsoleImpl),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsoleImpl {
    pub base: ConsoleDelegate,
}

pub static ConsoleImpl_VTABLE: rt::Const<(rt::VTable<ConsoleImpl_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConsoleImpl_vtable {
        Trace: ConsoleImpl::Trace,
        Debug: |p0, p1, p2| unsafe { ConsoleDelegate::Debug(p0 as *mut ConsoleDelegate, p1, p2) },
        Error: |p0, p1, p2| unsafe { ConsoleDelegate::Error(p0 as *mut ConsoleDelegate, p1, p2) },
        Info: |p0, p1, p2| unsafe { ConsoleDelegate::Info(p0 as *mut ConsoleDelegate, p1, p2) },
        Log: ConsoleImpl::Log,
        Warn: |p0, p1, p2| unsafe { ConsoleDelegate::Warn(p0 as *mut ConsoleDelegate, p1, p2) },
        Dir: |p0, p1, p2| unsafe { ConsoleDelegate::Dir(p0 as *mut ConsoleDelegate, p1, p2) },
        DirXml: |p0, p1, p2| unsafe { ConsoleDelegate::DirXml(p0 as *mut ConsoleDelegate, p1, p2) },
        Table: |p0, p1, p2| unsafe { ConsoleDelegate::Table(p0 as *mut ConsoleDelegate, p1, p2) },
        Trace_2: |p0, p1, p2| unsafe {
            ConsoleDelegate::Trace_ConsoleCallArguments_ref(p0 as *mut ConsoleDelegate, p1, p2)
        },
        Group: |p0, p1, p2| unsafe { ConsoleDelegate::Group(p0 as *mut ConsoleDelegate, p1, p2) },
        GroupCollapsed: |p0, p1, p2| unsafe { ConsoleDelegate::GroupCollapsed(p0 as *mut ConsoleDelegate, p1, p2) },
        GroupEnd: |p0, p1, p2| unsafe { ConsoleDelegate::GroupEnd(p0 as *mut ConsoleDelegate, p1, p2) },
        Clear: |p0, p1, p2| unsafe { ConsoleDelegate::Clear(p0 as *mut ConsoleDelegate, p1, p2) },
        Count: |p0, p1, p2| unsafe { ConsoleDelegate::Count(p0 as *mut ConsoleDelegate, p1, p2) },
        CountReset: |p0, p1, p2| unsafe { ConsoleDelegate::CountReset(p0 as *mut ConsoleDelegate, p1, p2) },
        Assert: |p0, p1, p2| unsafe { ConsoleDelegate::Assert(p0 as *mut ConsoleDelegate, p1, p2) },
        Profile: |p0, p1, p2| unsafe { ConsoleDelegate::Profile(p0 as *mut ConsoleDelegate, p1, p2) },
        ProfileEnd: |p0, p1, p2| unsafe { ConsoleDelegate::ProfileEnd(p0 as *mut ConsoleDelegate, p1, p2) },
        Time: |p0, p1, p2| unsafe { ConsoleDelegate::Time(p0 as *mut ConsoleDelegate, p1, p2) },
        TimeLog: |p0, p1, p2| unsafe { ConsoleDelegate::TimeLog(p0 as *mut ConsoleDelegate, p1, p2) },
        TimeEnd: |p0, p1, p2| unsafe { ConsoleDelegate::TimeEnd(p0 as *mut ConsoleDelegate, p1, p2) },
        TimeStamp: |p0, p1, p2| unsafe { ConsoleDelegate::TimeStamp(p0 as *mut ConsoleDelegate, p1, p2) },
        destroy: ConsoleImpl::dtor,
        delete: |p0| unsafe {
            ConsoleImpl::dtor(p0);
            GarbageCollected::<ConsoleImpl>::op_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl ConsoleImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ConsoleDelegate::new() };
        this.base.base.vptr = &raw const ConsoleImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConsoleDelegate::dtor(this as *mut ConsoleDelegate); }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn Log(this: *mut Self, info: *const ConsoleCallArguments, p2: *const ConsoleContext) {
        CompileRun_Local_Context(Isolate::GetCurrentContext(Isolate::GetCurrent()), c"1 + 1".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateConsole_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateConsole_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateConsole_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateConsole_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateConsole_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateConsole_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateConsole_Test),
    pub Setup: unsafe fn(*mut ThreadTerminationTest_TerminateConsole_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateConsole_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateConsole_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateConsole_Test_vtable {
        destroy: ThreadTerminationTest_TerminateConsole_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateConsole_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateConsole_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateConsole_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let console_impl = MakeGarbageCollected_ConsoleImpl(CppHeap::GetAllocationHandle(Isolate::GetCppHeap(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        )));
        SetConsoleDelegate(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            console_impl as *mut ConsoleDelegate,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopCancelTerminate),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        {
            // setup console global.
            let _inner_scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                c"console".as_ptr() as *const [i8; 8],
                new_string_type::kInternalized,
            );
            let console = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&Context::GetExtrasBindingObject(Local::<Context>::op_arrow(
                    &raw const context,
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(name),
            ));
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Value>::new_T_373::<String_>(name),
                console,
            ));
        }
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::check!(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"terminate(); console.log(); fail();".as_ptr()
            )
            .IsEmpty(),
            V8_Fatal,
            c"TryRunJS(\"terminate(); console.log(); fail();\").IsEmpty()"
        );
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(
            Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"isolate()->IsExecutionTerminating()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateConsole_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateConsole_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateConsole_Test_test_info_() {
    *ThreadTerminationTest_TerminateConsole_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8b61);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateConsole".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                764,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                764,
            ),
            unique_ptr_8b61::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateConsole_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateConsole_Test>::internal_new_7c72c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateConsole_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminationClearArrayJoinStack_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminationClearArrayJoinStack_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminationClearArrayJoinStack_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminationClearArrayJoinStack_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminationClearArrayJoinStack_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminationClearArrayJoinStack_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminationClearArrayJoinStack_Test),
    pub Setup: unsafe fn(
        *mut ThreadTerminationTest_TerminationClearArrayJoinStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminationClearArrayJoinStack_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminationClearArrayJoinStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminationClearArrayJoinStack_Test_vtable {
        destroy: ThreadTerminationTest_TerminationClearArrayJoinStack_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminationClearArrayJoinStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminationClearArrayJoinStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminationClearArrayJoinStack_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global_template = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopNoCall),
        );
        {
            let context = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            {
                rt::local!(try_catch, TryCatch);
                TryCatch::ctor(
                    try_catch,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                );
                let _try_catch = rt::guard(try_catch);
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var error = false;var a = [{toString(){if(error)loop()}}];function Join(){ return a.join();}; %PrepareFunctionForOptimization(Join);Join();%OptimizeFunctionOnNextCall(Join);error = true;Join();".as_ptr());
                rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
                rt::check!(
                    Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"isolate()->IsExecutionTerminating()"
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP_const_i8_ptr>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_f5b12(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsStringMatcherP_const_i8_ptr>(IsString_const_i8_ptr(c"1".as_ptr())), c"RunJS(\"a[0] = 1; Join();\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"a[0] = 1; Join();".as_ptr()));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            814,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let context = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope_2 = rt::guard(context_scope);
            {
                rt::local!(try_catch, TryCatch);
                TryCatch::ctor(
                    try_catch,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                );
                let _try_catch_2 = rt::guard(try_catch);
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                    this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    c"var a = [{toString(){loop()}}];function Join(){ return a.join();}; Join();".as_ptr(),
                );
                rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
                rt::check!(
                    Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"isolate()->IsExecutionTerminating()"
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP_const_i8_ptr>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_f5b12(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsStringMatcherP_const_i8_ptr>(IsString_const_i8_ptr(c"1".as_ptr())), c"RunJS(\"a[0] = 1; Join();\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"a[0] = 1; Join();".as_ptr()));
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            828,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        {
            let console_impl = MakeGarbageCollected_ConsoleImpl(CppHeap::GetAllocationHandle(Isolate::GetCppHeap(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            )));
            SetConsoleDelegate(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                console_impl as *mut ConsoleDelegate,
            );
            let _middle_scope =
                rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                )));
            let context = Context::New(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global_template),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope_3 = rt::guard(context_scope);
            {
                // setup console global.
                let _inner_scope =
                    rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    )));
                let name = String_::NewFromUtf8Literal_i8_array_ref::<8, 8>(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    c"console".as_ptr() as *const [i8; 8],
                    new_string_type::kInternalized,
                );
                let console = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
                    Local::<Object>::op_arrow(&Context::GetExtrasBindingObject(Local::<Context>::op_arrow(
                        &raw const context,
                    ))),
                    context,
                    Local::<Value>::new_T_373::<String_>(name),
                ));
                Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                    Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                    context,
                    Local::<Value>::new_T_373::<String_>(name),
                    console,
                ));
            }
            rt::check!(
                !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"!isolate()->IsExecutionTerminating()"
            );
            {
                rt::local!(try_catch, TryCatch);
                TryCatch::ctor(
                    try_catch,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                );
                let _try_catch_3 = rt::guard(try_catch);
                rt::check!(
                    !Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"!isolate()->IsExecutionTerminating()"
                );
                rt::check!(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"var a = [{toString(){terminate();console.log();fail()}}];function Join() {return a.join();}Join();".as_ptr()).IsEmpty(), V8_Fatal, c"TryRunJS(\"var a = [{toString(){terminate();console.log();fail()}}];\" \"function Join() {return a.join();}\" \"Join();\") .IsEmpty()");
                rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
                rt::check!(
                    Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"isolate()->IsExecutionTerminating()"
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<IsStringMatcherP_const_i8_ptr>::internal_call_Local_Value_i8_ptr_Local_Value_ref_const_1693_f5b12(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<IsStringMatcherP_const_i8_ptr>(IsString_const_i8_ptr(c"1".as_ptr())), c"RunJS(\"a[0] = 1; Join();\")".as_ptr(), &WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>, c"a[0] = 1; Join();".as_ptr()));
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                            858,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminationClearArrayJoinStack_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminationClearArrayJoinStack_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminationClearArrayJoinStack_Test_test_info_() {
    *ThreadTerminationTest_TerminationClearArrayJoinStack_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bb0);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminationClearArrayJoinStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                792,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                792,
            ),
            unique_ptr_8bb0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<ThreadTerminationTest_TerminationClearArrayJoinStack_Test>,
                >(TestFactoryImpl::<
                    ThreadTerminationTest_TerminationClearArrayJoinStack_Test,
                >::internal_new_ffc7a());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminationClearArrayJoinStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorSleeperThread {
    pub base: Thread,
    pub isolate_: *mut Isolate,
    pub sleep_ms_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminatorSleeperThread_vtable {
    pub destroy: unsafe fn(*mut TerminatorSleeperThread),
    pub delete: unsafe fn(*mut TerminatorSleeperThread),
    pub Run: unsafe fn(*mut TerminatorSleeperThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TerminatorSleeperThread),
    pub Dispatch: unsafe fn(*mut TerminatorSleeperThread),
}

impl rt::Destroy for TerminatorSleeperThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TerminatorSleeperThread) { TerminatorSleeperThread::dtor(this) }
}

pub static TerminatorSleeperThread_VTABLE: rt::Const<(rt::VTable<TerminatorSleeperThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TerminatorSleeperThread_vtable {
            destroy: TerminatorSleeperThread::dtor,
            delete: |p0| unsafe {
                TerminatorSleeperThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: TerminatorSleeperThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl TerminatorSleeperThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, sleep_ms: i32) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"TerminatorSlepperThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TerminatorSleeperThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).sleep_ms_ = sleep_ms;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        OS::Sleep(TimeDelta::FromMilliseconds((*this).sleep_ms_ as isize));
        Isolate::TerminateExecution((*this).isolate_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateRegExp_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateRegExp_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateRegExp_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateRegExp_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateRegExp_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateRegExp_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateRegExp_Test),
    pub Setup: unsafe fn(*mut ThreadTerminationTest_TerminateRegExp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateRegExp_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateRegExp_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateRegExp_Test_vtable {
        destroy: ThreadTerminationTest_TerminateRegExp_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateRegExp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateRegExp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateRegExp_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
        // We want to be stuck regexp execution, so no fallback to linear-time
        // engine.
        // TODO(mbid,v8:10765): Find a way to test interrupt support of the
        // experimental engine.
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).enable_experimental_regexp_engine_on_excessive_backtracks,
            false,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopCancelTerminate),
        );
        let context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::local!(try_catch, TryCatch);
        TryCatch::ctor(
            try_catch,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _try_catch = rt::guard(try_catch);
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::check!(
            !WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"var re = /(x+)+y$/; re.test('x');".as_ptr()
            )
            .base
            .base
            .IsEmpty(),
            V8_Fatal,
            c"!RunJS(\"var re = /(x+)+y$/; re.test('x');\").IsEmpty()"
        );
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
        rt::local!(terminator, TerminatorSleeperThread);
        TerminatorSleeperThread::ctor(
            terminator,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            100,
        );
        let _terminator = rt::guard(terminator);
        rt::check!(Thread::Start(terminator as *mut Thread), V8_Fatal, c"terminator.Start()");
        rt::check!(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::TryRunJS(
                this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                c"re.test('xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'); fail();".as_ptr()
            )
            .IsEmpty(),
            V8_Fatal,
            c"TryRunJS(\"re.test('xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx'); fail();\") .IsEmpty()"
        );
        rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
        rt::check!(
            Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"isolate()->IsExecutionTerminating()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateRegExp_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateRegExp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateRegExp_Test_test_info_() {
    *ThreadTerminationTest_TerminateRegExp_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3443);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateRegExp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                878,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                878,
            ),
            unique_ptr_3443::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateRegExp_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateRegExp_Test>::internal_new_70c5d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateRegExp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateInMicrotask_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateInMicrotask_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateInMicrotask_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateInMicrotask_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateInMicrotask_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateInMicrotask_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateInMicrotask_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateInMicrotask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateInMicrotask_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateInMicrotask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateInMicrotask_Test_vtable {
        destroy: ThreadTerminationTest_TerminateInMicrotask_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateInMicrotask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateInMicrotask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateInMicrotask_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(locker, Locker);
        Locker::ctor(
            locker,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _locker = rt::guard(locker);
        Isolate::SetMicrotasksPolicy(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            microtasks_policy::kExplicit,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopCancelTerminate),
        );
        let context1 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let context2 = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context1);
                let _context_scope = rt::guard(context_scope);
                rt::check!(
                    !Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"!isolate()->IsExecutionTerminating()"
                );
                rt::check!(
                    !WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::RunJS(
                        this as *mut WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        c"Promise.resolve().then(function() {terminate(); loop(); fail();})".as_ptr()
                    )
                    .base
                    .base
                    .IsEmpty(),
                    V8_Fatal,
                    c"!RunJS(\"Promise.resolve().then(function() {\" \"terminate(); loop(); fail();})\") .IsEmpty()"
                );
                rt::check!(!TryCatch::HasCaught(try_catch), V8_Fatal, c"!try_catch.HasCaught()");
            }
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context2);
                let _context_scope_2 = rt::guard(context_scope);
                rt::check!(
                    Local::<Context>::op_eq::<Context>(
                        &raw const context2,
                        &Isolate::GetCurrentContext(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                            )
                        )
                    ),
                    V8_Fatal,
                    c"context2 == isolate()->GetCurrentContext()"
                );
                rt::check!(
                    Local::<Context>::op_eq::<Context>(
                        &raw const context2,
                        &Isolate::GetEnteredOrMicrotaskContext(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        ))
                    ),
                    V8_Fatal,
                    c"context2 == isolate()->GetEnteredOrMicrotaskContext()"
                );
                rt::check!(
                    !Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"!isolate()->IsExecutionTerminating()"
                );
                Isolate::PerformMicrotaskCheckpoint(
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                );
                rt::check!(
                    Local::<Context>::op_eq::<Context>(
                        &raw const context2,
                        &Isolate::GetCurrentContext(
                            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                            )
                        )
                    ),
                    V8_Fatal,
                    c"context2 == isolate()->GetCurrentContext()"
                );
                rt::check!(
                    Local::<Context>::op_eq::<Context>(
                        &raw const context2,
                        &Isolate::GetEnteredOrMicrotaskContext(WithIsolateScopeMixin::<
                            WithIsolateMixin_TestWithPlatform,
                        >::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        ))
                    ),
                    V8_Fatal,
                    c"context2 == isolate()->GetEnteredOrMicrotaskContext()"
                );
                rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
                rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
                // Any further exectutions in this TryCatch scope would fail.
                rt::check!(
                    Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"isolate()->IsExecutionTerminating()"
                );
                rt::check!(
                    !StackGuard::CheckTerminateExecution(crate::src::execution::isolate::Isolate::stack_guard(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    )),
                    V8_Fatal,
                    c"!i_isolate()->stack_guard()->CheckTerminateExecution()"
                );
            }
        }
        rt::check!(
            !StackGuard::CheckTerminateExecution(crate::src::execution::isolate::Isolate::stack_guard(
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::i_isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )
            )),
            V8_Fatal,
            c"!i_isolate()->stack_guard()->CheckTerminateExecution()"
        );
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateInMicrotask_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateInMicrotask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateInMicrotask_Test_test_info_() {
    *ThreadTerminationTest_TerminateInMicrotask_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e641);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateInMicrotask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                905,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                905,
            ),
            unique_ptr_e641::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateInMicrotask_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateInMicrotask_Test>::internal_new_67025(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateInMicrotask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}

pub unsafe fn TerminationMicrotask(data: Local<Data>) {
    let isolate = Isolate::GetCurrent();
    // Make sure the C++ microtask executes code it the right context.
    rt::check!(
        Isolate::GetCurrentContext(isolate).base.base.IsEmpty(),
        V8_Fatal,
        c"isolate->GetCurrentContext().IsEmpty()"
    );
    let context = *(External::Value(
        Local::<External>::op_arrow(&data.v8_As_const_432_fa655::<External>()),
        kExternalPointerTypeTagDefault,
    ) as *mut Local<Context>);
    Isolate::TerminateExecution(isolate);
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    CompileRun_Local_Context(context, rt::EMPTY.as_ptr());
}

pub unsafe fn TerminationMicrotask_plain(p0: usize) { TerminationMicrotask(rt::same_bytes(p0)) }

pub unsafe fn UnreachableMicrotask(data: Local<Data>) { rt::fatal!(V8_Fatal, c"unreachable code") }

pub unsafe fn UnreachableMicrotask_plain(p0: usize) { UnreachableMicrotask(rt::same_bytes(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateInApiMicrotask_Test {
    pub base: ThreadTerminationTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTerminationTest_TerminateInApiMicrotask_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadTerminationTest_TerminateInApiMicrotask_Test),
    pub delete: unsafe fn(*mut ThreadTerminationTest_TerminateInApiMicrotask_Test),
    pub SetUp: unsafe fn(*mut ThreadTerminationTest_TerminateInApiMicrotask_Test),
    pub TearDown: unsafe fn(*mut ThreadTerminationTest_TerminateInApiMicrotask_Test),
    pub TestBody: unsafe fn(*mut ThreadTerminationTest_TerminateInApiMicrotask_Test),
    pub Setup:
        unsafe fn(*mut ThreadTerminationTest_TerminateInApiMicrotask_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadTerminationTest_TerminateInApiMicrotask_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadTerminationTest_TerminateInApiMicrotask_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadTerminationTest_TerminateInApiMicrotask_Test_vtable {
        destroy: ThreadTerminationTest_TerminateInApiMicrotask_Test::dtor,
        delete: |p0| unsafe {
            ThreadTerminationTest_TerminateInApiMicrotask_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ThreadTerminationTest_TerminateInApiMicrotask_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadTerminationTest_TerminateInApiMicrotask_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(locker, Locker);
        Locker::ctor(
            locker,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
        );
        let _locker = rt::guard(locker);
        Isolate::SetMicrotasksPolicy(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            microtasks_policy::kExplicit,
        );
        let _scope = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
        )));
        let global = ThreadTerminationTest::CreateGlobalTemplate(
            this as *mut ThreadTerminationTest,
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            Some(TerminateCurrentThread),
            Some(DoLoopCancelTerminate),
        );
        let mut context = Context::New(
            WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::v8_new_T_741_65e77(global),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::local!(try_catch, TryCatch);
            TryCatch::ctor(
                try_catch,
                WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                ),
            );
            let _try_catch = rt::guard(try_catch);
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context);
                let _context_scope = rt::guard(context_scope);
                rt::check!(
                    !Isolate::IsExecutionTerminating(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                        )
                    ),
                    V8_Fatal,
                    c"!isolate()->IsExecutionTerminating()"
                );
                let microtask_queue = Context::GetMicrotaskQueue(Local::<Context>::op_arrow(&raw const context));
                crate::src::execution::microtask_queue::MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                    microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    Some(TerminationMicrotask_plain),
                    Local::<Data>::new_T_373::<External>(External::New(
                        WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                            this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        ),
                        &raw mut context as *mut rt::c_void,
                        kExternalPointerTypeTagDefault,
                    )),
                );
                crate::src::execution::microtask_queue::MicrotaskQueue::EnqueueMicrotask_Isolate_ptr_fn_Local_Data(
                    microtask_queue as *mut crate::src::execution::microtask_queue::MicrotaskQueue,
                    WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ),
                    Some(UnreachableMicrotask_plain),
                    Local::<Data>::new_T_373::<Primitive>(Undefined(WithIsolateScopeMixin::<
                        WithIsolateMixin_TestWithPlatform,
                    >::isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                    ))),
                );
            }
            // Trigger microtask checkpoint without active context.
            Isolate::PerformMicrotaskCheckpoint(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            ));
            rt::check!(TryCatch::HasCaught(try_catch), V8_Fatal, c"try_catch.HasCaught()");
            rt::check!(TryCatch::HasTerminated(try_catch), V8_Fatal, c"try_catch.HasTerminated()");
            rt::check!(
                Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                    this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
                )),
                V8_Fatal,
                c"isolate()->IsExecutionTerminating()"
            );
        }
        rt::check!(
            !Isolate::IsExecutionTerminating(WithIsolateScopeMixin::<WithIsolateMixin_TestWithPlatform>::isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>
            )),
            V8_Fatal,
            c"!isolate()->IsExecutionTerminating()"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadTerminationTest::ctor(this as *mut ThreadTerminationTest);
        *(this as *mut *const rt::Table) =
            &raw const ThreadTerminationTest_TerminateInApiMicrotask_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadTerminationTest_TerminateInApiMicrotask_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadTerminationTest_TerminateInApiMicrotask_Test_test_info_() {
    *ThreadTerminationTest_TerminateInApiMicrotask_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15db);
        string::ctor_0(t_1.p(), c"ThreadTerminationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TerminateInApiMicrotask".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_ThreadTerminationTest(),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                955,
            ),
            SuiteApiResolver::<ThreadTerminationTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/execution/thread-termination-unittest.cc".as_ptr(),
                955,
            ),
            unique_ptr_15db::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadTerminationTest_TerminateInApiMicrotask_Test>>(
                    TestFactoryImpl::<ThreadTerminationTest_TerminateInApiMicrotask_Test>::internal_new_f0b34(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadTerminationTest_TerminateInApiMicrotask_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadTerminationTest::dtor(this as *mut ThreadTerminationTest); }
}
