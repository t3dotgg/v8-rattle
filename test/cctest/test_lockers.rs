// Copyright 2007-2011 the V8 project authors. All rights reserved.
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
// From test/cctest/test-lockers.cc

use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams, Isolate_Scope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::unique_ptr::{unique_ptr_8c68, unique_ptr_KangarooThread};
use crate::lib::__vector::vector::vector_JoinableThread_ptr;
use crate::src::api::api::{RegisterExtension, ValidateCallbackInfo_Value};
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::cctest::cctest::{CcTest, CompileRun, LocalContext, v8_str};
use crate::test_::shared::copies::lib::__memory::unique_ptr::make_unique_Extension_0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeCodeThread {
    pub base: SandboxableThread,
    pub isolate_: *mut Isolate,
    pub context_: Persistent<Context>,
    /// The code that triggers the deoptimization.
    pub source_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeCodeThread_vtable {
    pub destroy: unsafe fn(*mut DeoptimizeCodeThread),
    pub delete: unsafe fn(*mut DeoptimizeCodeThread),
    pub Run: unsafe fn(*mut DeoptimizeCodeThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut DeoptimizeCodeThread),
    pub Dispatch: unsafe fn(*mut DeoptimizeCodeThread),
}

impl rt::Destroy for DeoptimizeCodeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizeCodeThread) { DeoptimizeCodeThread::dtor(this) }
}

pub static DeoptimizeCodeThread_VTABLE: rt::Const<(rt::VTable<DeoptimizeCodeThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeoptimizeCodeThread_vtable {
            destroy: DeoptimizeCodeThread::dtor,
            delete: |p0| unsafe {
                DeoptimizeCodeThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: DeoptimizeCodeThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
        },
    },));

impl DeoptimizeCodeThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const DeoptimizeCodeThread_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::dtor(&raw mut (*this).context_);
        SandboxableThread::dtor(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>, trigger: *const i8) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"DeoptimizeCodeThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const DeoptimizeCodeThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Persistent::<Context>::new_Isolate_ptr(isolate, context);
        (*this).source_ = trigger;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(locker, Locker);
        Locker::ctor(locker, (*this).isolate_);
        let _locker = rt::guard(locker);
        Isolate::Enter((*this).isolate_);
        {
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
            let context =
                Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            // This code triggers deoptimization of some function that will be
            // used in a different thread.
            CompileRun((*this).source_);
        }
        Isolate::Exit((*this).isolate_);
    }
}

pub unsafe fn UnlockForDeoptimization(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    // Gets the pointer to the thread that will trigger the deoptimization of the
    // code.
    let deoptimizer = Isolate::GetData(isolate, 0) as *mut DeoptimizeCodeThread;
    {
        // Exits and unlocks the isolate.
        Isolate::Exit(isolate);
        rt::local!(unlocker, Unlocker);
        Unlocker::ctor(unlocker, isolate);
        let _unlocker = rt::guard(unlocker);
        // Starts the deoptimizing thread.
        rt::check!(Thread::Start(deoptimizer as *mut Thread), V8_Fatal, c"deoptimizer->Start()");
        // Waits for deoptimization to finish.
        Thread::Join(deoptimizer as *mut Thread);
    }
    // The deoptimizing thread has finished its work, and the isolate
    // will now be used by the current thread.
    Isolate::Enter(isolate);
}

pub unsafe fn UnlockForDeoptimizationIfReady(info: *const FunctionCallbackInfo<Value>) {
    rt::check!(ValidateCallbackInfo_Value(info), V8_Fatal, c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let ready_to_deoptimize = Isolate::GetData(isolate, 1) as *mut bool;
    if *ready_to_deoptimize {
        // The test should enter here only once, so put the flag back to false.
        *ready_to_deoptimize = false;
        // Gets the pointer to the thread that will trigger the deoptimization of
        // the code.
        let deoptimizer = Isolate::GetData(isolate, 0) as *mut DeoptimizeCodeThread;
        {
            // Exits and unlocks the thread.
            Isolate::Exit(isolate);
            rt::local!(unlocker, Unlocker);
            Unlocker::ctor(unlocker, isolate);
            let _unlocker = rt::guard(unlocker);
            // Starts the thread that deoptimizes the function.
            rt::check!(Thread::Start(deoptimizer as *mut Thread), V8_Fatal, c"deoptimizer->Start()");
            // Waits for the deoptimizing thread to finish.
            Thread::Join(deoptimizer as *mut Thread);
        }
        // The deoptimizing thread has finished its work, and the isolate
        // will now be used by the current thread.
        Isolate::Enter(isolate);
    }
}

pub unsafe fn TestLazyDeoptimizationMultithread() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    {
        rt::local!(locker, Locker);
        Locker::ctor(locker, isolate);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let trigger_deopt: *const i8 = c"obj = { y: 0, x: 1 };".as_ptr();
        // We use the isolate to pass arguments to the UnlockForDeoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::local!(deoptimize_thread, DeoptimizeCodeThread);
        DeoptimizeCodeThread::ctor(deoptimize_thread, isolate, context, trigger_deopt);
        let _deoptimize_thread = rt::guard(deoptimize_thread);
        Isolate::SetData(isolate, 0, deoptimize_thread as *mut rt::c_void);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::New(
            isolate,
            Some(UnlockForDeoptimization),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let fun = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
            context,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"unlock_for_deoptimization".as_ptr())),
                Local::<Value>::new_T_373::<Function>(fun)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized in another
        // thread.
        CompileRun(c"var b = false; var obj = { x: 1 };function f() { g(); return obj.x; }function g() { if (b) { unlock_for_deoptimization(); } }%NeverOptimizeFunction(g);%PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f);f();".as_ptr());
        // Trigger the unlocking.
        let v = CompileRun(c"b = true; f();".as_ptr());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. If the replacement did not happen on this
        // thread's stack, then the test will fail here.
        rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            rt::f64_to_i32(Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const v),
                context,
            ))),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == static_cast<int>(v->NumberValue(context).FromJust())");
    }
    Isolate::Dispose(isolate);
}

pub static register_test_LazyDeoptimizationMultithread: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LazyDeoptimizationMultithread() {
    CcTest::ctor(
        register_test_LazyDeoptimizationMultithread.p(),
        Some(TestLazyDeoptimizationMultithread),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LazyDeoptimizationMultithread".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LazyDeoptimizationMultithread.p());
}

pub unsafe fn TestLazyDeoptimizationMultithreadWithNatives() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    {
        rt::local!(locker, Locker);
        Locker::ctor(locker, isolate);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let trigger_deopt: *const i8 = c"%DeoptimizeFunction(f);".as_ptr();
        // We use the isolate to pass arguments to the UnlockForDeoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::local!(deoptimize_thread, DeoptimizeCodeThread);
        DeoptimizeCodeThread::ctor(deoptimize_thread, isolate, context, trigger_deopt);
        let _deoptimize_thread = rt::guard(deoptimize_thread);
        Isolate::SetData(isolate, 0, deoptimize_thread as *mut rt::c_void);
        let mut ready_to_deopt = false;
        Isolate::SetData(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::New(
            isolate,
            Some(UnlockForDeoptimizationIfReady),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let fun = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
            context,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"unlock_for_deoptimization".as_ptr())),
                Local::<Value>::new_T_373::<Function>(fun)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized in another
        // thread.
        CompileRun(c"var obj = { x: 1 };function f() { g(); return obj.x;}function g() {   unlock_for_deoptimization(); }%NeverOptimizeFunction(g);%PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f);".as_ptr());
        // Trigger the unlocking.
        ready_to_deopt = true;
        Isolate::SetData(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        let v = CompileRun(c"f();".as_ptr());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. Otherwise, the test will fail here.
        rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            rt::f64_to_i32(Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const v),
                context,
            ))),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == static_cast<int>(v->NumberValue(context).FromJust())");
    }
    Isolate::Dispose(isolate);
}

pub static register_test_LazyDeoptimizationMultithreadWithNatives: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LazyDeoptimizationMultithreadWithNatives() {
    CcTest::ctor(
        register_test_LazyDeoptimizationMultithreadWithNatives.p(),
        Some(TestLazyDeoptimizationMultithreadWithNatives),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LazyDeoptimizationMultithreadWithNatives".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LazyDeoptimizationMultithreadWithNatives.p());
}

pub unsafe fn TestEagerDeoptimizationMultithread() {
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    {
        rt::local!(locker, Locker);
        Locker::ctor(locker, isolate);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let trigger_deopt: *const i8 = c"f({y: 0, x: 1});".as_ptr();
        // We use the isolate to pass arguments to the UnlockForDeoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::local!(deoptimize_thread, DeoptimizeCodeThread);
        DeoptimizeCodeThread::ctor(deoptimize_thread, isolate, context, trigger_deopt);
        let _deoptimize_thread = rt::guard(deoptimize_thread);
        Isolate::SetData(isolate, 0, deoptimize_thread as *mut rt::c_void);
        let mut ready_to_deopt = false;
        Isolate::SetData(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::New(
            isolate,
            Some(UnlockForDeoptimizationIfReady),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let fun = MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&raw const fun_templ),
            context,
        ));
        rt::check!(
            Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(&raw const context))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"unlock_for_deoptimization".as_ptr())),
                Local::<Value>::new_T_373::<Function>(fun)
            )),
            V8_Fatal,
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized by another thread.
        CompileRun(c"function f(obj) { unlock_for_deoptimization(); return obj.x; }%PrepareFunctionForOptimization(f);f({x: 1}); f({x: 1});%OptimizeFunctionOnNextCall(f);f({x: 1});".as_ptr());
        // Trigger the unlocking.
        ready_to_deopt = true;
        Isolate::SetData(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        let v = CompileRun(c"f({x: 1});".as_ptr());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. Otherwise, the test will fail here.
        rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            rt::f64_to_i32(Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&raw const v),
                context,
            ))),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == static_cast<int>(v->NumberValue(context).FromJust())");
    }
    Isolate::Dispose(isolate);
}

pub static register_test_EagerDeoptimizationMultithread: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_EagerDeoptimizationMultithread() {
    CcTest::ctor(
        register_test_EagerDeoptimizationMultithread.p(),
        Some(TestEagerDeoptimizationMultithread),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"EagerDeoptimizationMultithread".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_EagerDeoptimizationMultithread.p());
}

/// Migrating an isolate
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KangarooThread {
    pub base: SandboxableThread,
    pub isolate_: *mut Isolate,
    pub context_: Persistent<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KangarooThread_vtable {
    pub destroy: unsafe fn(*mut KangarooThread),
    pub delete: unsafe fn(*mut KangarooThread),
    pub Run: unsafe fn(*mut KangarooThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut KangarooThread),
    pub Dispatch: unsafe fn(*mut KangarooThread),
}

pub static KangarooThread_VTABLE: rt::Const<(rt::VTable<KangarooThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KangarooThread_vtable {
        destroy: KangarooThread::dtor,
        delete: |p0| unsafe {
            KangarooThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: KangarooThread::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl KangarooThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const KangarooThread_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::dtor(&raw mut (*this).context_);
        SandboxableThread::dtor(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32(c"KangarooThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = &raw const KangarooThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Persistent::<Context>::new_Isolate_ptr(isolate, context);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        {
            rt::local!(locker, Locker);
            Locker::ctor(locker, (*this).isolate_);
            let _locker = rt::guard(locker);
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            let _scope = rt::scoped(HandleScope::new((*this).isolate_));
            let context =
                Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            let v = CompileRun(c"getValue()".as_ptr());
            rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                30,
                rt::f64_to_i32(Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                    Local::<Value>::op_arrow(&raw const v),
                    context,
                ))),
            );
            rt::check!(_cmp, V8_Fatal, c"30 == static_cast<int>(v->NumberValue(context).FromJust())");
        }
        {
            rt::local!(locker, Locker);
            Locker::ctor(locker, (*this).isolate_);
            let _locker_2 = rt::guard(locker);
            let _isolate_scope_2 = rt::scoped(Isolate_Scope::new((*this).isolate_));
            let _scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
            let context =
                Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope_2 = rt::guard(context_scope);
            let v = CompileRun(c"getValue()".as_ptr());
            rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                30,
                rt::f64_to_i32(Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                    Local::<Value>::op_arrow(&raw const v),
                    context,
                ))),
            );
            rt::check!(_cmp, V8_Fatal, c"30 == static_cast<int>(v->NumberValue(context).FromJust())");
        }
        Isolate::Dispose((*this).isolate_);
    }
}

/// Migrates an isolate from one thread to another
pub unsafe fn TestKangarooIsolates() {
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    let mut thread1 = unique_ptr_KangarooThread::new_157();
    let _thread1 = rt::guard(&raw mut thread1);
    {
        rt::local!(locker, Locker);
        Locker::ctor(locker, isolate);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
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
        CompileRun(c"function getValue() { return 30; }".as_ptr());
        let p_1 = rt::operator_new(size_of::<KangarooThread>()) as *mut KangarooThread;
        KangarooThread::ctor(p_1, isolate, context);
        unique_ptr_KangarooThread::reset_KangarooThread_ptr(&raw mut thread1, p_1);
    }
    rt::check!(Thread::Start(&raw mut (*thread1.op_arrow()).base.base), V8_Fatal, c"thread1->Start()");
    Thread::Join(&raw mut (*thread1.op_arrow()).base.base);
}

pub static register_test_KangarooIsolates: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_KangarooIsolates() {
    CcTest::ctor(
        register_test_KangarooIsolates.p(),
        Some(TestKangarooIsolates),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"KangarooIsolates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_KangarooIsolates.p());
}

pub unsafe fn CalcFibAndCheck(context: Local<Context>) {
    let v = CompileRun(c"function fib(n) {  if (n <= 2) return 1;  return fib(n-1) + fib(n-2);}fib(10)".as_ptr());
    rt::check!(Value::IsNumber(Local::<Value>::op_arrow(&raw const v)), V8_Fatal, c"v->IsNumber()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        55,
        rt::f64_to_i32(Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
            Local::<Value>::op_arrow(&raw const v),
            context,
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"55 == static_cast<int>(v->NumberValue(context).FromJust())");
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThread_vtable {
    pub destroy: unsafe fn(*mut JoinableThread),
    pub delete: unsafe fn(*mut JoinableThread),
    pub Run: unsafe fn(*mut JoinableThread),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThread {
    pub vptr: *const rt::Table,
    pub name_: *const i8,
    pub semaphore_: Semaphore,
    pub thread_: JoinableThread_ThreadWithSemaphore,
}

pub static JoinableThread_VTABLE: rt::Const<(rt::VTable<JoinableThread_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JoinableThread_vtable {
        destroy: JoinableThread::dtor,
        delete: |p0| unsafe {
            JoinableThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: |p0| rt::pure_virtual(),
    },
},));

impl JoinableThread {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, name: *const i8) {
        (*this).vptr = &raw const JoinableThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).name_ = name;
        Semaphore::ctor(&raw mut (*this).semaphore_, 0);
        JoinableThread_ThreadWithSemaphore::ctor(&raw mut (*this).thread_, this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).vptr = &raw const JoinableThread_VTABLE.0.0.slots as *const rt::Table;
        JoinableThread_ThreadWithSemaphore::dtor(&raw mut (*this).thread_);
        Semaphore::dtor(&raw mut (*this).semaphore_);
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self) {
        rt::check!(Thread::Start(&raw mut (*this).thread_.base.base), V8_Fatal, c"thread_.Start()");
    }

    #[inline]
    pub unsafe fn Join(this: *mut Self) {
        Semaphore::Wait(&raw mut (*this).semaphore_);
        Thread::Join(&raw mut (*this).thread_.base.base);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThread_ThreadWithSemaphore {
    pub base: SandboxableThread,
    pub joinable_thread_: *mut JoinableThread,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThread_ThreadWithSemaphore_vtable {
    pub destroy: unsafe fn(*mut JoinableThread_ThreadWithSemaphore),
    pub delete: unsafe fn(*mut JoinableThread_ThreadWithSemaphore),
    pub Run: unsafe fn(*mut JoinableThread_ThreadWithSemaphore),
    pub NotifyStartedAndDispatch: unsafe fn(*mut JoinableThread_ThreadWithSemaphore),
    pub Dispatch: unsafe fn(*mut JoinableThread_ThreadWithSemaphore),
}

pub static JoinableThread_ThreadWithSemaphore_VTABLE: rt::Const<(
    rt::VTable<JoinableThread_ThreadWithSemaphore_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JoinableThread_ThreadWithSemaphore_vtable {
        destroy: JoinableThread_ThreadWithSemaphore::dtor,
        delete: |p0| unsafe {
            JoinableThread_ThreadWithSemaphore::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: JoinableThread_ThreadWithSemaphore::Run,
        NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
        Dispatch: |p0| unsafe { SandboxableThread::Dispatch(p0 as *mut SandboxableThread) },
    },
},));

impl JoinableThread_ThreadWithSemaphore {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SandboxableThread::dtor(this as *mut SandboxableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, joinable_thread: *mut JoinableThread) {
        SandboxableThread::ctor(
            this as *mut SandboxableThread,
            &Thread_Options::new_i8_ptr_i32((*joinable_thread).name_, 0),
        );
        (*this).base.base.vptr = &raw const JoinableThread_ThreadWithSemaphore_VTABLE.0.0.slots as *const rt::Table;
        (*this).joinable_thread_ = joinable_thread;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        ((**((*this).joinable_thread_ as *const *const JoinableThread_vtable)).Run)((*this).joinable_thread_);
        Semaphore::Signal(&raw mut (*(*this).joinable_thread_).semaphore_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateLockingThreadWithLocalContext {
    pub base: JoinableThread,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateLockingThreadWithLocalContext_vtable {
    pub destroy: unsafe fn(*mut IsolateLockingThreadWithLocalContext),
    pub delete: unsafe fn(*mut IsolateLockingThreadWithLocalContext),
    pub Run: unsafe fn(*mut IsolateLockingThreadWithLocalContext),
}

impl rt::Destroy for IsolateLockingThreadWithLocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateLockingThreadWithLocalContext) {
        IsolateLockingThreadWithLocalContext::dtor(this)
    }
}

pub static IsolateLockingThreadWithLocalContext_VTABLE: rt::Const<(
    rt::VTable<IsolateLockingThreadWithLocalContext_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateLockingThreadWithLocalContext_vtable {
        destroy: IsolateLockingThreadWithLocalContext::dtor,
        delete: |p0| unsafe {
            IsolateLockingThreadWithLocalContext::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: IsolateLockingThreadWithLocalContext::Run,
    },
},));

impl IsolateLockingThreadWithLocalContext {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::ctor(this as *mut JoinableThread, c"IsolateLockingThread".as_ptr());
        (*this).base.vptr = &raw const IsolateLockingThreadWithLocalContext_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(locker, Locker);
        Locker::ctor(locker, (*this).isolate_);
        let _locker = rt::guard(locker);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(local_context, LocalContext);
        LocalContext::ctor_Isolate_ptr(
            local_context,
            (*this).isolate_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _local_context = rt::guard(local_context);
        CalcFibAndCheck(LocalContext::local(local_context));
    }
}

pub unsafe fn StartJoinAndDeleteThreads(threads: *const vector_JoinableThread_ptr) {
    for thread in rt::each(
        vector_JoinableThread_ptr::begin_const(threads).__i_,
        vector_JoinableThread_ptr::end_const(threads).__i_,
    ) {
        JoinableThread::Start(*thread);
    }
    for thread in rt::each(
        vector_JoinableThread_ptr::begin_const(threads).__i_,
        vector_JoinableThread_ptr::end_const(threads).__i_,
    ) {
        JoinableThread::Join(*thread);
    }
    for thread in rt::each(
        vector_JoinableThread_ptr::begin_const(threads).__i_,
        vector_JoinableThread_ptr::end_const(threads).__i_,
    ) {
        if !(*thread).is_null() {
            ((**(*thread as *const *const JoinableThread_vtable)).delete)(*thread);
        }
    }
}

/// Run many threads all locking on the same isolate
pub unsafe fn TestIsolateLockingStress() {
    let kNThreads: i32 = 100;
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    for _ in 0..kNThreads {
        let p_1 = rt::operator_new(size_of::<IsolateLockingThreadWithLocalContext>())
            as *mut IsolateLockingThreadWithLocalContext;
        IsolateLockingThreadWithLocalContext::ctor(p_1, isolate);
        vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Dispose(isolate);
}

pub static register_test_IsolateLockingStress: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsolateLockingStress() {
    CcTest::ctor(
        register_test_IsolateLockingStress.p(),
        Some(TestIsolateLockingStress),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"IsolateLockingStress".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsolateLockingStress.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateNestedLockingThread {
    pub base: JoinableThread,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateNestedLockingThread_vtable {
    pub destroy: unsafe fn(*mut IsolateNestedLockingThread),
    pub delete: unsafe fn(*mut IsolateNestedLockingThread),
    pub Run: unsafe fn(*mut IsolateNestedLockingThread),
}

pub static IsolateNestedLockingThread_VTABLE: rt::Const<(rt::VTable<IsolateNestedLockingThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsolateNestedLockingThread_vtable {
            destroy: IsolateNestedLockingThread::dtor,
            delete: |p0| unsafe {
                IsolateNestedLockingThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: IsolateNestedLockingThread::Run,
        },
    },));

impl IsolateNestedLockingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::ctor(this as *mut JoinableThread, c"IsolateNestedLocking".as_ptr());
        (*this).base.vptr = &raw const IsolateNestedLockingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(lock, Locker);
        Locker::ctor(lock, (*this).isolate_);
        let _lock = rt::guard(lock);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        rt::local!(local_context, LocalContext);
        LocalContext::ctor_Isolate_ptr(
            local_context,
            (*this).isolate_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _local_context = rt::guard(local_context);
        {
            rt::local!(another_lock, Locker);
            Locker::ctor(another_lock, (*this).isolate_);
            let _another_lock = rt::guard(another_lock);
            CalcFibAndCheck(LocalContext::local(local_context));
        }
        {
            rt::local!(another_lock, Locker);
            Locker::ctor(another_lock, (*this).isolate_);
            let _another_lock_2 = rt::guard(another_lock);
            CalcFibAndCheck(LocalContext::local(local_context));
        }
    }
}

/// Run  many threads with nested locks
pub unsafe fn TestIsolateNestedLocking() {
    let kNThreads: i32 = 100;
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    for _ in 0..kNThreads {
        let p_1 = rt::operator_new(size_of::<IsolateNestedLockingThread>()) as *mut IsolateNestedLockingThread;
        IsolateNestedLockingThread::ctor(p_1, isolate);
        vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Dispose(isolate);
}

pub static register_test_IsolateNestedLocking: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsolateNestedLocking() {
    CcTest::ctor(
        register_test_IsolateNestedLocking.p(),
        Some(TestIsolateNestedLocking),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"IsolateNestedLocking".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsolateNestedLocking.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeparateIsolatesLocksNonexclusiveThread {
    pub base: JoinableThread,
    pub isolate1_: *mut Isolate,
    pub isolate2_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeparateIsolatesLocksNonexclusiveThread_vtable {
    pub destroy: unsafe fn(*mut SeparateIsolatesLocksNonexclusiveThread),
    pub delete: unsafe fn(*mut SeparateIsolatesLocksNonexclusiveThread),
    pub Run: unsafe fn(*mut SeparateIsolatesLocksNonexclusiveThread),
}

pub static SeparateIsolatesLocksNonexclusiveThread_VTABLE: rt::Const<(
    rt::VTable<SeparateIsolatesLocksNonexclusiveThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SeparateIsolatesLocksNonexclusiveThread_vtable {
        destroy: SeparateIsolatesLocksNonexclusiveThread::dtor,
        delete: |p0| unsafe {
            SeparateIsolatesLocksNonexclusiveThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: SeparateIsolatesLocksNonexclusiveThread::Run,
    },
},));

impl SeparateIsolatesLocksNonexclusiveThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate1: *mut Isolate, isolate2: *mut Isolate) {
        JoinableThread::ctor(this as *mut JoinableThread, c"SeparateIsolatesLocksNonexclusiveThread".as_ptr());
        (*this).base.vptr = &raw const SeparateIsolatesLocksNonexclusiveThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate1_ = isolate1;
        (*this).isolate2_ = isolate2;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(lock, Locker);
        Locker::ctor(lock, (*this).isolate1_);
        let _lock = rt::guard(lock);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate1_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate1_));
        rt::local!(local_context, LocalContext);
        LocalContext::ctor_Isolate_ptr(
            local_context,
            (*this).isolate1_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new(),
        );
        let _local_context = rt::guard(local_context);
        rt::local!(threadB, IsolateLockingThreadWithLocalContext);
        IsolateLockingThreadWithLocalContext::ctor(threadB, (*this).isolate2_);
        let _threadB = rt::guard(threadB);
        JoinableThread::Start(threadB as *mut JoinableThread);
        CalcFibAndCheck(LocalContext::local(local_context));
        JoinableThread::Join(threadB as *mut JoinableThread);
    }
}

/// Run parallel threads that lock and access different isolates in parallel
pub unsafe fn TestSeparateIsolatesLocksNonexclusive() {
    let kNThreads: i32 = 100;
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate1 = Isolate::New(create_params);
    let isolate2 = Isolate::New(create_params);
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    for _ in 0..kNThreads {
        let p_1 = rt::operator_new(size_of::<SeparateIsolatesLocksNonexclusiveThread>())
            as *mut SeparateIsolatesLocksNonexclusiveThread;
        SeparateIsolatesLocksNonexclusiveThread::ctor(p_1, isolate1, isolate2);
        vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Dispose(isolate2);
    Isolate::Dispose(isolate1);
}

pub static register_test_SeparateIsolatesLocksNonexclusive: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SeparateIsolatesLocksNonexclusive() {
    CcTest::ctor(
        register_test_SeparateIsolatesLocksNonexclusive.p(),
        Some(TestSeparateIsolatesLocksNonexclusive),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"SeparateIsolatesLocksNonexclusive".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SeparateIsolatesLocksNonexclusive.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockIsolateAndCalculateFibSharedContextThread {
    pub base: JoinableThread,
    pub isolate_: *mut Isolate,
    pub context_: Persistent<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockIsolateAndCalculateFibSharedContextThread_vtable {
    pub destroy: unsafe fn(*mut LockIsolateAndCalculateFibSharedContextThread),
    pub delete: unsafe fn(*mut LockIsolateAndCalculateFibSharedContextThread),
    pub Run: unsafe fn(*mut LockIsolateAndCalculateFibSharedContextThread),
}

impl rt::Destroy for LockIsolateAndCalculateFibSharedContextThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockIsolateAndCalculateFibSharedContextThread) {
        LockIsolateAndCalculateFibSharedContextThread::dtor(this)
    }
}

pub static LockIsolateAndCalculateFibSharedContextThread_VTABLE: rt::Const<(
    rt::VTable<LockIsolateAndCalculateFibSharedContextThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LockIsolateAndCalculateFibSharedContextThread_vtable {
        destroy: LockIsolateAndCalculateFibSharedContextThread::dtor,
        delete: |p0| unsafe {
            LockIsolateAndCalculateFibSharedContextThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: LockIsolateAndCalculateFibSharedContextThread::Run,
    },
},));

impl LockIsolateAndCalculateFibSharedContextThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr =
            &raw const LockIsolateAndCalculateFibSharedContextThread_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::dtor(&raw mut (*this).context_);
        JoinableThread::dtor(this as *mut JoinableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        JoinableThread::ctor(this as *mut JoinableThread, c"LockIsolateAndCalculateFibThread".as_ptr());
        (*this).base.vptr =
            &raw const LockIsolateAndCalculateFibSharedContextThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Persistent::<Context>::new_Isolate_ptr(isolate, context);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(lock, Locker);
        Locker::ctor(lock, (*this).isolate_);
        let _lock = rt::guard(lock);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        CalcFibAndCheck(context);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockerUnlockerThread {
    pub base: JoinableThread,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockerUnlockerThread_vtable {
    pub destroy: unsafe fn(*mut LockerUnlockerThread),
    pub delete: unsafe fn(*mut LockerUnlockerThread),
    pub Run: unsafe fn(*mut LockerUnlockerThread),
}

pub static LockerUnlockerThread_VTABLE: rt::Const<(rt::VTable<LockerUnlockerThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LockerUnlockerThread_vtable {
            destroy: LockerUnlockerThread::dtor,
            delete: |p0| unsafe {
                LockerUnlockerThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LockerUnlockerThread::Run,
        },
    },));

impl LockerUnlockerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::ctor(this as *mut JoinableThread, c"LockerUnlockerThread".as_ptr());
        (*this).base.vptr = &raw const LockerUnlockerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        Isolate::DiscardThreadSpecificMetadata((*this).isolate_); // No-op
        {
            rt::local!(lock, Locker);
            Locker::ctor(lock, (*this).isolate_);
            let _lock = rt::guard(lock);
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
            let context = Context::New(
                (*this).isolate_,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context);
                let _context_scope = rt::guard(context_scope);
                CalcFibAndCheck(context);
            }
            {
                rt::local!(thread, LockIsolateAndCalculateFibSharedContextThread);
                LockIsolateAndCalculateFibSharedContextThread::ctor(thread, (*this).isolate_, context);
                let _thread = rt::guard(thread);
                Isolate::Exit((*this).isolate_);
                rt::local!(unlocker, Unlocker);
                Unlocker::ctor(unlocker, (*this).isolate_);
                let _unlocker = rt::guard(unlocker);
                JoinableThread::Start(thread as *mut JoinableThread);
                JoinableThread::Join(thread as *mut JoinableThread);
            }
            Isolate::Enter((*this).isolate_);
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context);
                let _context_scope_2 = rt::guard(context_scope);
                CalcFibAndCheck(context);
            }
        }
        Isolate::DiscardThreadSpecificMetadata((*this).isolate_);
        Isolate::DiscardThreadSpecificMetadata((*this).isolate_); // No-op
    }
}

/// Use unlocker inside of a Locker, multiple threads.
pub unsafe fn TestLockerUnlocker() {
    let kNThreads: i32 = 100;
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    for _ in 0..kNThreads {
        let p_1 = rt::operator_new(size_of::<LockerUnlockerThread>()) as *mut LockerUnlockerThread;
        LockerUnlockerThread::ctor(p_1, isolate);
        vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Dispose(isolate);
}

pub static register_test_LockerUnlocker: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LockerUnlocker() {
    CcTest::ctor(
        register_test_LockerUnlocker.p(),
        Some(TestLockerUnlocker),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockerUnlocker".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LockerUnlocker.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockTwiceAndUnlockThread {
    pub base: JoinableThread,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockTwiceAndUnlockThread_vtable {
    pub destroy: unsafe fn(*mut LockTwiceAndUnlockThread),
    pub delete: unsafe fn(*mut LockTwiceAndUnlockThread),
    pub Run: unsafe fn(*mut LockTwiceAndUnlockThread),
}

pub static LockTwiceAndUnlockThread_VTABLE: rt::Const<(rt::VTable<LockTwiceAndUnlockThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LockTwiceAndUnlockThread_vtable {
            destroy: LockTwiceAndUnlockThread::dtor,
            delete: |p0| unsafe {
                LockTwiceAndUnlockThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LockTwiceAndUnlockThread::Run,
        },
    },));

impl LockTwiceAndUnlockThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::ctor(this as *mut JoinableThread, c"LockTwiceAndUnlockThread".as_ptr());
        (*this).base.vptr = &raw const LockTwiceAndUnlockThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(lock, Locker);
        Locker::ctor(lock, (*this).isolate_);
        let _lock = rt::guard(lock);
        let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
        let context = Context::New(
            (*this).isolate_,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            CalcFibAndCheck(context);
        }
        {
            rt::local!(second_lock, Locker);
            Locker::ctor(second_lock, (*this).isolate_);
            let _second_lock = rt::guard(second_lock);
            {
                rt::local!(thread, LockIsolateAndCalculateFibSharedContextThread);
                LockIsolateAndCalculateFibSharedContextThread::ctor(thread, (*this).isolate_, context);
                let _thread = rt::guard(thread);
                Isolate::Exit((*this).isolate_);
                rt::local!(unlocker, Unlocker);
                Unlocker::ctor(unlocker, (*this).isolate_);
                let _unlocker = rt::guard(unlocker);
                JoinableThread::Start(thread as *mut JoinableThread);
                JoinableThread::Join(thread as *mut JoinableThread);
            }
        }
        Isolate::Enter((*this).isolate_);
        {
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope_2 = rt::guard(context_scope);
            CalcFibAndCheck(context);
        }
    }
}

/// Use Unlocker inside two Lockers.
pub unsafe fn TestLockTwiceAndUnlock() {
    let kNThreads: i32 = 100;
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    for _ in 0..kNThreads {
        let p_1 = rt::operator_new(size_of::<LockTwiceAndUnlockThread>()) as *mut LockTwiceAndUnlockThread;
        LockTwiceAndUnlockThread::ctor(p_1, isolate);
        vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Dispose(isolate);
}

pub static register_test_LockTwiceAndUnlock: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LockTwiceAndUnlock() {
    CcTest::ctor(
        register_test_LockTwiceAndUnlock.p(),
        Some(TestLockTwiceAndUnlock),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockTwiceAndUnlock".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LockTwiceAndUnlock.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockAndUnlockDifferentIsolatesThread {
    pub base: JoinableThread,
    pub isolate1_: *mut Isolate,
    pub isolate2_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockAndUnlockDifferentIsolatesThread_vtable {
    pub destroy: unsafe fn(*mut LockAndUnlockDifferentIsolatesThread),
    pub delete: unsafe fn(*mut LockAndUnlockDifferentIsolatesThread),
    pub Run: unsafe fn(*mut LockAndUnlockDifferentIsolatesThread),
}

impl rt::Destroy for LockAndUnlockDifferentIsolatesThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockAndUnlockDifferentIsolatesThread) {
        LockAndUnlockDifferentIsolatesThread::dtor(this)
    }
}

pub static LockAndUnlockDifferentIsolatesThread_VTABLE: rt::Const<(
    rt::VTable<LockAndUnlockDifferentIsolatesThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LockAndUnlockDifferentIsolatesThread_vtable {
        destroy: LockAndUnlockDifferentIsolatesThread::dtor,
        delete: |p0| unsafe {
            LockAndUnlockDifferentIsolatesThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: LockAndUnlockDifferentIsolatesThread::Run,
    },
},));

impl LockAndUnlockDifferentIsolatesThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate1: *mut Isolate, isolate2: *mut Isolate) {
        JoinableThread::ctor(this as *mut JoinableThread, c"LockAndUnlockDifferentIsolatesThread".as_ptr());
        (*this).base.vptr = &raw const LockAndUnlockDifferentIsolatesThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate1_ = isolate1;
        (*this).isolate2_ = isolate2;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        let mut thread = unique_ptr_8c68::new_157();
        let _thread = rt::guard(&raw mut thread);
        rt::local!(lock1, Locker);
        Locker::ctor(lock1, (*this).isolate1_);
        let _lock1 = rt::guard(lock1);
        rt::check!(Locker::IsLocked((*this).isolate1_), V8_Fatal, c"v8::Locker::IsLocked(isolate1_)");
        rt::check!(!Locker::IsLocked((*this).isolate2_), V8_Fatal, c"!v8::Locker::IsLocked(isolate2_)");
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate1_));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate1_));
            let context1 = Context::New(
                (*this).isolate1_,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context1);
                let _context_scope = rt::guard(context_scope);
                CalcFibAndCheck(context1);
            }
            let p_1 = rt::operator_new(size_of::<LockIsolateAndCalculateFibSharedContextThread>())
                as *mut LockIsolateAndCalculateFibSharedContextThread;
            LockIsolateAndCalculateFibSharedContextThread::ctor(p_1, (*this).isolate1_, context1);
            unique_ptr_8c68::reset_LockIsolateAndCalculateFibSharedContextThread_ptr(&raw mut thread, p_1);
        }
        {
            rt::local!(unlock1, Unlocker);
            Unlocker::ctor(unlock1, (*this).isolate1_);
            let _unlock1 = rt::guard(unlock1);
            rt::local!(lock2, Locker);
            Locker::ctor(lock2, (*this).isolate2_);
            let _lock2 = rt::guard(lock2);
            rt::check!(!Locker::IsLocked((*this).isolate1_), V8_Fatal, c"!v8::Locker::IsLocked(isolate1_)");
            rt::check!(Locker::IsLocked((*this).isolate2_), V8_Fatal, c"v8::Locker::IsLocked(isolate2_)");
            let _isolate_scope_2 = rt::scoped(Isolate_Scope::new((*this).isolate2_));
            let _handle_scope_2 = rt::scoped(HandleScope::new((*this).isolate2_));
            let context2 = Context::New(
                (*this).isolate2_,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context2);
                let _context_scope_2 = rt::guard(context_scope);
                CalcFibAndCheck(context2);
            }
            rt::check!(!Locker::IsLocked((*this).isolate1_), V8_Fatal, c"!v8::Locker::IsLocked(isolate1_)");
            rt::check!(Locker::IsLocked((*this).isolate2_), V8_Fatal, c"v8::Locker::IsLocked(isolate2_)");
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context2);
            let _context_scope_3 = rt::guard(context_scope);
            JoinableThread::Start(thread.op_arrow() as *mut JoinableThread);
            CalcFibAndCheck(context2);
            JoinableThread::Join(thread.op_arrow() as *mut JoinableThread);
        }
    }
}

/// Lock two isolates and unlock one of them.
pub unsafe fn TestLockAndUnlockDifferentIsolates() {
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate1 = Isolate::New(create_params);
    let isolate2 = Isolate::New(create_params);
    rt::local!(thread, LockAndUnlockDifferentIsolatesThread);
    LockAndUnlockDifferentIsolatesThread::ctor(thread, isolate1, isolate2);
    let _thread = rt::guard(thread);
    JoinableThread::Start(thread as *mut JoinableThread);
    JoinableThread::Join(thread as *mut JoinableThread);
    Isolate::Dispose(isolate2);
    Isolate::Dispose(isolate1);
}

pub static register_test_LockAndUnlockDifferentIsolates: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LockAndUnlockDifferentIsolates() {
    CcTest::ctor(
        register_test_LockAndUnlockDifferentIsolates.p(),
        Some(TestLockAndUnlockDifferentIsolates),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockAndUnlockDifferentIsolates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LockAndUnlockDifferentIsolates.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockThread {
    pub base: JoinableThread,
    pub isolate_: *mut Isolate,
    pub context_: Persistent<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockThread_vtable {
    pub destroy: unsafe fn(*mut LockUnlockLockThread),
    pub delete: unsafe fn(*mut LockUnlockLockThread),
    pub Run: unsafe fn(*mut LockUnlockLockThread),
}

pub static LockUnlockLockThread_VTABLE: rt::Const<(rt::VTable<LockUnlockLockThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LockUnlockLockThread_vtable {
            destroy: LockUnlockLockThread::dtor,
            delete: |p0| unsafe {
                LockUnlockLockThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: LockUnlockLockThread::Run,
        },
    },));

impl LockUnlockLockThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const LockUnlockLockThread_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::dtor(&raw mut (*this).context_);
        JoinableThread::dtor(this as *mut JoinableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        JoinableThread::ctor(this as *mut JoinableThread, c"LockUnlockLockThread".as_ptr());
        (*this).base.vptr = &raw const LockUnlockLockThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).context_ = Persistent::<Context>::new_Isolate_ptr(isolate, context);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(lock1, Locker);
        Locker::ctor(lock1, (*this).isolate_);
        let _lock1 = rt::guard(lock1);
        rt::check!(Locker::IsLocked((*this).isolate_), V8_Fatal, c"v8::Locker::IsLocked(isolate_)");
        rt::check!(!Locker::IsLocked(CcTest::isolate()), V8_Fatal, c"!v8::Locker::IsLocked(CcTest::isolate())");
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new((*this).isolate_));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate_));
            let context =
                Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            CalcFibAndCheck(context);
        }
        {
            rt::local!(unlock1, Unlocker);
            Unlocker::ctor(unlock1, (*this).isolate_);
            let _unlock1 = rt::guard(unlock1);
            rt::check!(!Locker::IsLocked((*this).isolate_), V8_Fatal, c"!v8::Locker::IsLocked(isolate_)");
            rt::check!(!Locker::IsLocked(CcTest::isolate()), V8_Fatal, c"!v8::Locker::IsLocked(CcTest::isolate())");
            {
                rt::local!(lock2, Locker);
                Locker::ctor(lock2, (*this).isolate_);
                let _lock2 = rt::guard(lock2);
                let _isolate_scope_2 = rt::scoped(Isolate_Scope::new((*this).isolate_));
                let _handle_scope_2 = rt::scoped(HandleScope::new((*this).isolate_));
                rt::check!(Locker::IsLocked((*this).isolate_), V8_Fatal, c"v8::Locker::IsLocked(isolate_)");
                rt::check!(!Locker::IsLocked(CcTest::isolate()), V8_Fatal, c"!v8::Locker::IsLocked(CcTest::isolate())");
                let context =
                    Local::<Context>::v8_New_Isolate_ptr_T_4951b((*this).isolate_, &raw const (*this).context_.base);
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context);
                let _context_scope_2 = rt::guard(context_scope);
                CalcFibAndCheck(context);
            }
        }
    }
}

/// Locker inside an Unlocker inside a Locker.
pub unsafe fn TestLockUnlockLockMultithreaded() {
    let kNThreads: i32 = 100;
    rt::local!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::New(create_params);
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    {
        rt::local!(locker_, Locker);
        Locker::ctor(locker_, isolate);
        let _locker_ = rt::guard(locker_);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::New(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        for _ in 0..kNThreads {
            let p_1 = rt::operator_new(size_of::<LockUnlockLockThread>()) as *mut LockUnlockLockThread;
            LockUnlockLockThread::ctor(p_1, isolate, context);
            vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
        }
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Dispose(isolate);
}

pub static register_test_LockUnlockLockMultithreaded: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LockUnlockLockMultithreaded() {
    CcTest::ctor(
        register_test_LockUnlockLockMultithreaded.p(),
        Some(TestLockUnlockLockMultithreaded),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockUnlockLockMultithreaded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LockUnlockLockMultithreaded.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockDefaultIsolateThread {
    pub base: JoinableThread,
    pub context_: Persistent<Context>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockDefaultIsolateThread_vtable {
    pub destroy: unsafe fn(*mut LockUnlockLockDefaultIsolateThread),
    pub delete: unsafe fn(*mut LockUnlockLockDefaultIsolateThread),
    pub Run: unsafe fn(*mut LockUnlockLockDefaultIsolateThread),
}

pub static LockUnlockLockDefaultIsolateThread_VTABLE: rt::Const<(
    rt::VTable<LockUnlockLockDefaultIsolateThread_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LockUnlockLockDefaultIsolateThread_vtable {
        destroy: LockUnlockLockDefaultIsolateThread::dtor,
        delete: |p0| unsafe {
            LockUnlockLockDefaultIsolateThread::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Run: LockUnlockLockDefaultIsolateThread::Run,
    },
},));

impl LockUnlockLockDefaultIsolateThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const LockUnlockLockDefaultIsolateThread_VTABLE.0.0.slots as *const rt::Table;
        Persistent::<Context>::dtor(&raw mut (*this).context_);
        JoinableThread::dtor(this as *mut JoinableThread);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, context: Local<Context>) {
        JoinableThread::ctor(this as *mut JoinableThread, c"LockUnlockLockDefaultIsolateThread".as_ptr());
        (*this).base.vptr = &raw const LockUnlockLockDefaultIsolateThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).context_ = Persistent::<Context>::new_Isolate_ptr(CcTest::isolate(), context);
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(lock1, Locker);
        Locker::ctor(lock1, CcTest::isolate());
        let _lock1 = rt::guard(lock1);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(CcTest::isolate()));
            let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
            let context =
                Local::<Context>::v8_New_Isolate_ptr_T_4951b(CcTest::isolate(), &raw const (*this).context_.base);
            rt::local!(context_scope, Context_Scope);
            Context_Scope::ctor(context_scope, context);
            let _context_scope = rt::guard(context_scope);
            CalcFibAndCheck(context);
        }
        {
            rt::local!(unlock1, Unlocker);
            Unlocker::ctor(unlock1, CcTest::isolate());
            let _unlock1 = rt::guard(unlock1);
            {
                rt::local!(lock2, Locker);
                Locker::ctor(lock2, CcTest::isolate());
                let _lock2 = rt::guard(lock2);
                let _isolate_scope_2 = rt::scoped(Isolate_Scope::new(CcTest::isolate()));
                let _handle_scope_2 = rt::scoped(HandleScope::new(CcTest::isolate()));
                let context =
                    Local::<Context>::v8_New_Isolate_ptr_T_4951b(CcTest::isolate(), &raw const (*this).context_.base);
                rt::local!(context_scope, Context_Scope);
                Context_Scope::ctor(context_scope, context);
                let _context_scope_2 = rt::guard(context_scope);
                CalcFibAndCheck(context);
            }
        }
    }
}

/// Locker inside an Unlocker inside a Locker for default isolate.
pub unsafe fn TestLockUnlockLockDefaultIsolateMultithreaded() {
    let kNThreads: i32 = 100;
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    Isolate::Exit(CcTest::isolate());
    {
        rt::local!(locker_, Locker);
        Locker::ctor(locker_, CcTest::isolate());
        let _locker_ = rt::guard(locker_);
        let _isolate_scope = rt::scoped(Isolate_Scope::new(CcTest::isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
        let context = Context::New(
            CcTest::isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        for _ in 0..kNThreads {
            let p_1 = rt::operator_new(size_of::<LockUnlockLockDefaultIsolateThread>())
                as *mut LockUnlockLockDefaultIsolateThread;
            LockUnlockLockDefaultIsolateThread::ctor(p_1, context);
            vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
        }
    }
    StartJoinAndDeleteThreads(&raw const threads);
    Isolate::Enter(CcTest::isolate());
}

pub static register_test_LockUnlockLockDefaultIsolateMultithreaded: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_LockUnlockLockDefaultIsolateMultithreaded() {
    CcTest::ctor(
        register_test_LockUnlockLockDefaultIsolateMultithreaded.p(),
        Some(TestLockUnlockLockDefaultIsolateMultithreaded),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockUnlockLockDefaultIsolateMultithreaded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_LockUnlockLockDefaultIsolateMultithreaded.p());
}

pub unsafe fn TestRegress1433() {
    for _ in 0..10i32 {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::New(create_params);
        {
            rt::local!(lock, Locker);
            Locker::ctor(lock, isolate);
            let _lock = rt::guard(lock);
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::New(
                isolate,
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
            let source = v8_str(c"1+1".as_ptr());
            let script = MaybeLocal::<Script>::ToLocalChecked(&mut Script::Compile(
                context,
                source,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            let result = MaybeLocal::<Value>::ToLocalChecked(&mut Script::Run(
                Local::<Script>::op_arrow(&raw const script),
                context,
            ));
            rt::local!(utf8, String__Utf8Value);
            String__Utf8Value::ctor(utf8, isolate, result);
            let _utf8 = rt::guard(utf8);
        }
        Isolate::Dispose(isolate);
    }
}

pub static register_test_Regress1433: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress1433() {
    CcTest::ctor(
        register_test_Regress1433.p(),
        Some(TestRegress1433),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"Regress1433".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Regress1433.p());
}

pub static kSimpleExtensionSource: rt::Global<*const i8> =
    rt::Global::new(c"(function Foo() {  return 4;})() ".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGenesisThread {
    pub base: JoinableThread,
    pub count_: i32,
    pub extension_names_: *mut *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGenesisThread_vtable {
    pub destroy: unsafe fn(*mut IsolateGenesisThread),
    pub delete: unsafe fn(*mut IsolateGenesisThread),
    pub Run: unsafe fn(*mut IsolateGenesisThread),
}

pub static IsolateGenesisThread_VTABLE: rt::Const<(rt::VTable<IsolateGenesisThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsolateGenesisThread_vtable {
            destroy: IsolateGenesisThread::dtor,
            delete: |p0| unsafe {
                IsolateGenesisThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: IsolateGenesisThread::Run,
        },
    },));

impl IsolateGenesisThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JoinableThread::dtor(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, count: i32, extension_names: *mut *const i8) {
        JoinableThread::ctor(this as *mut JoinableThread, c"IsolateGenesisThread".as_ptr());
        (*this).base.vptr = &raw const IsolateGenesisThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).count_ = count;
        (*this).extension_names_ = extension_names;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        rt::local!(create_params, Isolate_CreateParams);
        Isolate_CreateParams::ctor(create_params);
        let _create_params = rt::guard(create_params);
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::New(create_params);
        {
            let _isolate_scope = rt::scoped(Isolate_Scope::new(isolate));
            let mut extensions = ExtensionConfiguration::new_i32((*this).count_, (*this).extension_names_);
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            Context::New(
                isolate,
                &raw mut extensions,
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
        }
        Isolate::Dispose(isolate);
    }
}

/// Test installing extensions in separate isolates concurrently.
/// http://code.google.com/p/v8/issues/detail?id=1821
pub unsafe fn TestExtensionsRegistration() {
    let kNThreads: i32 = 40;
    let mut extension_names: [*const i8; 8] = [
        c"test0".as_ptr(),
        c"test1".as_ptr(),
        c"test2".as_ptr(),
        c"test3".as_ptr(),
        c"test4".as_ptr(),
        c"test5".as_ptr(),
        c"test6".as_ptr(),
        c"test7".as_ptr(),
    ];
    for name in rt::values_in(&raw const extension_names) {
        RegisterExtension(make_unique_Extension_0(
            name,
            *kSimpleExtensionSource.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        ));
    }
    let mut threads = vector_JoinableThread_ptr::new();
    let _threads = rt::guard(&raw mut threads);
    vector_JoinableThread_ptr::__Cr_reserve_usize_4df19(&raw mut threads, kNThreads as usize);
    for _ in 0..kNThreads {
        let p_1 = rt::operator_new(size_of::<IsolateGenesisThread>()) as *mut IsolateGenesisThread;
        IsolateGenesisThread::ctor(p_1, 8, &raw mut extension_names as *mut *const i8);
        vector_JoinableThread_ptr::__Cr_push_back_T_780bf(&raw mut threads, p_1 as *mut JoinableThread);
    }
    StartJoinAndDeleteThreads(&raw const threads);
}

pub static register_test_ExtensionsRegistration: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ExtensionsRegistration() {
    CcTest::ctor(
        register_test_ExtensionsRegistration.p(),
        Some(TestExtensionsRegistration),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"ExtensionsRegistration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_ExtensionsRegistration.p());
}
