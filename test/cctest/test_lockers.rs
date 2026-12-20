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

use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_message::ScriptOrigin;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::api::api::{register_extension, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::cctest::cctest::{CcTest, LocalContext, compile_run_str, v8_str};
use crate::test_::shared::copies::lib::memory::make_unique;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeCodeThread {
    pub base: SandboxableThread,
    pub isolate: *mut Isolate,
    pub context: Persistent<Context>,
    /// The code that triggers the deoptimization.
    pub source: *const i8,
}

impl DeoptimizeCodeThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_CODE_THREAD_VTABLE);
        Persistent::<Context>::destroy(&raw mut (*this).context);
        SandboxableThread::destroy(this as *mut SandboxableThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: Local<Context>, trigger: *const i8) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"DeoptimizeCodeThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = rt::table!(DEOPTIMIZE_CODE_THREAD_VTABLE);
        (*this).isolate = isolate;
        (*this).context = Persistent::<Context>::with_isolate(isolate, context);
        (*this).source = trigger;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(locker = Locker::construct((*this).isolate));
        Isolate::enter((*this).isolate);
        {
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
            rt::object!(context_scope = ContextScope::construct(context));
            // This code triggers deoptimization of some function that will be
            // used in a different thread.
            compile_run_str((*this).source);
        }
        Isolate::exit((*this).isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeCodeThreadVtable {
    pub destroy: unsafe fn(*mut DeoptimizeCodeThread),
    pub delete: unsafe fn(*mut DeoptimizeCodeThread),
    pub run: unsafe fn(*mut DeoptimizeCodeThread),
    pub notify_started_and_dispatch: unsafe fn(*mut DeoptimizeCodeThread),
    pub dispatch: unsafe fn(*mut DeoptimizeCodeThread),
}

impl rt::Destroy for DeoptimizeCodeThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeoptimizeCodeThread) { DeoptimizeCodeThread::destroy(this) }
}

pub static DEOPTIMIZE_CODE_THREAD_VTABLE: rt::Const<(rt::VTable<DeoptimizeCodeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeoptimizeCodeThreadVtable {
            destroy: DeoptimizeCodeThread::destroy,
            delete: |p0| unsafe {
                DeoptimizeCodeThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: DeoptimizeCodeThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

pub unsafe fn unlock_for_deoptimization(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    // Gets the pointer to the thread that will trigger the deoptimization of the
    // code.
    let deoptimizer = Isolate::get_data(isolate, 0) as *mut DeoptimizeCodeThread;
    {
        // Exits and unlocks the isolate.
        Isolate::exit(isolate);
        rt::object!(unlocker = Unlocker::construct(isolate));
        // Starts the deoptimizing thread.
        check!(Thread::start(deoptimizer as *mut Thread), c"deoptimizer->Start()");
        // Waits for deoptimization to finish.
        Thread::join(deoptimizer as *mut Thread);
    }
    // The deoptimizing thread has finished its work, and the isolate
    // will now be used by the current thread.
    Isolate::enter(isolate);
}

pub unsafe fn unlock_for_deoptimization_if_ready(info: *const FunctionCallbackInfo<Value>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
    let ready_to_deoptimize = Isolate::get_data(isolate, 1) as *mut bool;
    if *ready_to_deoptimize {
        // The test should enter here only once, so put the flag back to false.
        *ready_to_deoptimize = false;
        // Gets the pointer to the thread that will trigger the deoptimization of
        // the code.
        let deoptimizer = Isolate::get_data(isolate, 0) as *mut DeoptimizeCodeThread;
        {
            // Exits and unlocks the thread.
            Isolate::exit(isolate);
            rt::object!(unlocker = Unlocker::construct(isolate));
            // Starts the thread that deoptimizes the function.
            check!(Thread::start(deoptimizer as *mut Thread), c"deoptimizer->Start()");
            // Waits for the deoptimizing thread to finish.
            Thread::join(deoptimizer as *mut Thread);
        }
        // The deoptimizing thread has finished its work, and the isolate
        // will now be used by the current thread.
        Isolate::enter(isolate);
    }
}

pub unsafe fn test_lazy_deoptimization_multithread() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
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
        // We use the isolate to pass arguments to the unlock_for_deoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::object!(deoptimize_thread = DeoptimizeCodeThread::construct(isolate, context, trigger_deopt));
        Isolate::set_data(isolate, 0, deoptimize_thread as *mut rt::c_void);
        rt::object!(context_scope = ContextScope::construct(context));
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::make(
            isolate,
            Some(unlock_for_deoptimization),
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
        let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun_templ),
            context,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(v8_str(c"unlock_for_deoptimization".as_ptr())),
                Local::<Value>::from_local_function(fun)
            )),
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized in another
        // thread.
        compile_run_str(c"var b = false; var obj = { x: 1 };function f() { g(); return obj.x; }function g() { if (b) { unlock_for_deoptimization(); } }%NeverOptimizeFunction(g);%PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f);f();".as_ptr());
        // Trigger the unlocking.
        let v = compile_run_str(c"b = true; f();".as_ptr());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. If the replacement did not happen on this
        // thread's stack, then the test will fail here.
        check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
        check_eq!(
            1,
            rt::f64_to_i32(Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&raw const v),
                context
            ))),
            c"1 == static_cast<int>(v->NumberValue(context).FromJust())"
        );
    }
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lazy_deoptimization_multithread() {
    CcTest::construct(
        REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD.p(),
        Some(test_lazy_deoptimization_multithread),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LazyDeoptimizationMultithread".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD.p());
}

pub unsafe fn test_lazy_deoptimization_multithread_with_natives() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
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
        // We use the isolate to pass arguments to the unlock_for_deoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::object!(deoptimize_thread = DeoptimizeCodeThread::construct(isolate, context, trigger_deopt));
        Isolate::set_data(isolate, 0, deoptimize_thread as *mut rt::c_void);
        let mut ready_to_deopt = false;
        Isolate::set_data(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        rt::object!(context_scope = ContextScope::construct(context));
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::make(
            isolate,
            Some(unlock_for_deoptimization_if_ready),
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
        let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun_templ),
            context,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(v8_str(c"unlock_for_deoptimization".as_ptr())),
                Local::<Value>::from_local_function(fun)
            )),
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized in another
        // thread.
        compile_run_str(c"var obj = { x: 1 };function f() { g(); return obj.x;}function g() {   unlock_for_deoptimization(); }%NeverOptimizeFunction(g);%PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f);".as_ptr());
        // Trigger the unlocking.
        ready_to_deopt = true;
        Isolate::set_data(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        let v = compile_run_str(c"f();".as_ptr());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. Otherwise, the test will fail here.
        check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
        check_eq!(
            1,
            rt::f64_to_i32(Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&raw const v),
                context
            ))),
            c"1 == static_cast<int>(v->NumberValue(context).FromJust())"
        );
    }
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD_WITH_NATIVES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lazy_deoptimization_multithread_with_natives() {
    CcTest::construct(
        REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD_WITH_NATIVES.p(),
        Some(test_lazy_deoptimization_multithread_with_natives),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LazyDeoptimizationMultithreadWithNatives".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD_WITH_NATIVES.p());
}

pub unsafe fn test_eager_deoptimization_multithread() {
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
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
        // We use the isolate to pass arguments to the unlock_for_deoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::object!(deoptimize_thread = DeoptimizeCodeThread::construct(isolate, context, trigger_deopt));
        Isolate::set_data(isolate, 0, deoptimize_thread as *mut rt::c_void);
        let mut ready_to_deopt = false;
        Isolate::set_data(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        rt::object!(context_scope = ContextScope::construct(context));
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::make(
            isolate,
            Some(unlock_for_deoptimization_if_ready),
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
        let fun = MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&raw const fun_templ),
            context,
        ));
        check!(
            Maybe::<bool>::from_just_move(&mut Object::set(
                Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
                context,
                Local::<Value>::from_local(v8_str(c"unlock_for_deoptimization".as_ptr())),
                Local::<Value>::from_local_function(fun)
            )),
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized by another thread.
        compile_run_str(c"function f(obj) { unlock_for_deoptimization(); return obj.x; }%PrepareFunctionForOptimization(f);f({x: 1}); f({x: 1});%OptimizeFunctionOnNextCall(f);f({x: 1});".as_ptr());
        // Trigger the unlocking.
        ready_to_deopt = true;
        Isolate::set_data(isolate, 1, &raw mut ready_to_deopt as *mut rt::c_void);
        let v = compile_run_str(c"f({x: 1});".as_ptr());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. Otherwise, the test will fail here.
        check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
        check_eq!(
            1,
            rt::f64_to_i32(Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&raw const v),
                context
            ))),
            c"1 == static_cast<int>(v->NumberValue(context).FromJust())"
        );
    }
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_EAGER_DEOPTIMIZATION_MULTITHREAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_eager_deoptimization_multithread() {
    CcTest::construct(
        REGISTER_TEST_EAGER_DEOPTIMIZATION_MULTITHREAD.p(),
        Some(test_eager_deoptimization_multithread),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"EagerDeoptimizationMultithread".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EAGER_DEOPTIMIZATION_MULTITHREAD.p());
}

/// Migrating an isolate
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KangarooThread {
    pub base: SandboxableThread,
    pub isolate: *mut Isolate,
    pub context: Persistent<Context>,
}

impl KangarooThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const KangarooThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(KANGAROO_THREAD_VTABLE);
        Persistent::<Context>::destroy(&raw mut (*this).context);
        SandboxableThread::destroy(this as *mut SandboxableThread);
    }
}

rt::forward!(KangarooThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl KangarooThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name(c"KangarooThread".as_ptr(), 0),
        );
        (*this).base.base.vptr = rt::table!(KANGAROO_THREAD_VTABLE);
        (*this).isolate = isolate;
        (*this).context = Persistent::<Context>::with_isolate(isolate, context);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        {
            rt::object!(locker = Locker::construct((*this).isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
            rt::object!(context_scope = ContextScope::construct(context));
            let v = compile_run_str(c"getValue()".as_ptr());
            check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
            check_eq!(
                30,
                rt::f64_to_i32(Maybe::<f64>::from_just_move(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const v),
                    context
                ))),
                c"30 == static_cast<int>(v->NumberValue(context).FromJust())"
            );
        }
        {
            rt::object!(locker = Locker::construct((*this).isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let _scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
            rt::object!(context_scope = ContextScope::construct(context));
            let v = compile_run_str(c"getValue()".as_ptr());
            check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
            check_eq!(
                30,
                rt::f64_to_i32(Maybe::<f64>::from_just_move(&mut Value::number_value(
                    Local::<Value>::arrow(&raw const v),
                    context
                ))),
                c"30 == static_cast<int>(v->NumberValue(context).FromJust())"
            );
        }
        Isolate::dispose((*this).isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KangarooThreadVtable {
    pub destroy: unsafe fn(*mut KangarooThread),
    pub delete: unsafe fn(*mut KangarooThread),
    pub run: unsafe fn(*mut KangarooThread),
    pub notify_started_and_dispatch: unsafe fn(*mut KangarooThread),
    pub dispatch: unsafe fn(*mut KangarooThread),
}

pub static KANGAROO_THREAD_VTABLE: rt::Const<(rt::VTable<KangarooThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: KangarooThreadVtable {
        destroy: KangarooThread::destroy,
        delete: |p0| unsafe {
            KangarooThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: KangarooThread::run,
        notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
        dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
    },
},));

/// Migrates an isolate from one thread to another
pub unsafe fn test_kangaroo_isolates() {
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    rt::scoped!(unique_ptr<KangarooThread, default_delete<KangarooThread>>, thread1 = unique_ptr::<KangarooThread, default_delete<KangarooThread>>::new());
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        compile_run_str(c"function getValue() { return 30; }".as_ptr());
        let p = rt::operator_new(size_of::<KangarooThread>()) as *mut KangarooThread;
        KangarooThread::construct(p, isolate, context);
        unique_ptr::<KangarooThread, default_delete<KangarooThread>>::reset_ptr::<(), (), ()>(&raw mut thread1, p);
    }
    check!(Thread::start(&raw mut (*thread1.arrow()).base.base), c"thread1->Start()");
    Thread::join(&raw mut (*thread1.arrow()).base.base);
}

pub static REGISTER_TEST_KANGAROO_ISOLATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_kangaroo_isolates() {
    CcTest::construct(
        REGISTER_TEST_KANGAROO_ISOLATES.p(),
        Some(test_kangaroo_isolates),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"KangarooIsolates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_KANGAROO_ISOLATES.p());
}

pub unsafe fn calc_fib_and_check(context: Local<Context>) {
    let v = compile_run_str(c"function fib(n) {  if (n <= 2) return 1;  return fib(n-1) + fib(n-2);}fib(10)".as_ptr());
    check!(Value::is_number(Local::<Value>::arrow(&raw const v)), c"v->IsNumber()");
    check_eq!(
        55,
        rt::f64_to_i32(Maybe::<f64>::from_just_move(&mut Value::number_value(
            Local::<Value>::arrow(&raw const v),
            context
        ))),
        c"55 == static_cast<int>(v->NumberValue(context).FromJust())"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThread {
    pub vptr: *const rt::Table,
    pub name: *const i8,
    pub semaphore: Semaphore,
    pub thread: ThreadWithSemaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSemaphore {
    pub base: SandboxableThread,
    pub joinable_thread: *mut JoinableThread,
}

impl ThreadWithSemaphore {
    #[inline]
    pub unsafe fn construct(this: *mut Self, joinable_thread: *mut JoinableThread) {
        SandboxableThread::construct(
            this as *mut SandboxableThread,
            &ThreadOptions::with_name((*joinable_thread).name, 0),
        );
        (*this).base.base.vptr = rt::table!(THREAD_WITH_SEMAPHORE_VTABLE);
        (*this).joinable_thread = joinable_thread;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        JoinableThread::run((*this).joinable_thread);
        Semaphore::signal(&raw mut (*(*this).joinable_thread).semaphore);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSemaphoreVtable {
    pub destroy: unsafe fn(*mut ThreadWithSemaphore),
    pub delete: unsafe fn(*mut ThreadWithSemaphore),
    pub run: unsafe fn(*mut ThreadWithSemaphore),
    pub notify_started_and_dispatch: unsafe fn(*mut ThreadWithSemaphore),
    pub dispatch: unsafe fn(*mut ThreadWithSemaphore),
}

impl JoinableThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *const i8) {
        (*this).vptr = rt::table!(JOINABLE_THREAD_VTABLE);
        (*this).name = name;
        Semaphore::construct(&raw mut (*this).semaphore, 0);
        ThreadWithSemaphore::construct(&raw mut (*this).thread, this);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const JoinableThreadVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).vptr = rt::table!(JOINABLE_THREAD_VTABLE);
        ThreadWithSemaphore::destroy(&raw mut (*this).thread);
        Semaphore::destroy(&raw mut (*this).semaphore);
    }

    #[inline]
    pub unsafe fn start(this: *mut Self) {
        check!(Thread::start(&raw mut (*this).thread.base.base), c"thread_.Start()");
    }

    #[inline]
    pub unsafe fn join(this: *mut Self) {
        Semaphore::wait(&raw mut (*this).semaphore);
        Thread::join(&raw mut (*this).thread.base.base);
    }

    #[inline(always)]
    pub unsafe fn run(this: *mut Self) { ((**(this as *const *const JoinableThreadVtable)).run)(this) }
}

impl ThreadWithSemaphore {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SandboxableThread::destroy(this as *mut SandboxableThread); }
}

pub static THREAD_WITH_SEMAPHORE_VTABLE: rt::Const<(rt::VTable<ThreadWithSemaphoreVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadWithSemaphoreVtable {
            destroy: ThreadWithSemaphore::destroy,
            delete: |p0| unsafe {
                ThreadWithSemaphore::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ThreadWithSemaphore::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { SandboxableThread::dispatch(p0 as *mut SandboxableThread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThreadVtable {
    pub destroy: unsafe fn(*mut JoinableThread),
    pub delete: unsafe fn(*mut JoinableThread),
    pub run: unsafe fn(*mut JoinableThread),
}

pub static JOINABLE_THREAD_VTABLE: rt::Const<(rt::VTable<JoinableThreadVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JoinableThreadVtable {
        destroy: JoinableThread::destroy,
        delete: |p0| unsafe {
            JoinableThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateLockingThreadWithLocalContext {
    pub base: JoinableThread,
    pub isolate: *mut Isolate,
}

impl IsolateLockingThreadWithLocalContext {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::construct(this as *mut JoinableThread, c"IsolateLockingThread".as_ptr());
        (*this).base.vptr = rt::table!(ISOLATE_LOCKING_THREAD_WITH_LOCAL_CONTEXT_VTABLE);
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(locker = Locker::construct((*this).isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(
            local_context = LocalContext::construct_with_isolate(
                (*this).isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        calc_fib_and_check(LocalContext::local(local_context));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateLockingThreadWithLocalContextVtable {
    pub destroy: unsafe fn(*mut IsolateLockingThreadWithLocalContext),
    pub delete: unsafe fn(*mut IsolateLockingThreadWithLocalContext),
    pub run: unsafe fn(*mut IsolateLockingThreadWithLocalContext),
}

impl rt::Destroy for IsolateLockingThreadWithLocalContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut IsolateLockingThreadWithLocalContext) {
        IsolateLockingThreadWithLocalContext::destroy(this)
    }
}

pub static ISOLATE_LOCKING_THREAD_WITH_LOCAL_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<IsolateLockingThreadWithLocalContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsolateLockingThreadWithLocalContextVtable {
        destroy: IsolateLockingThreadWithLocalContext::destroy,
        delete: |p0| unsafe {
            IsolateLockingThreadWithLocalContext::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: IsolateLockingThreadWithLocalContext::run,
    },
},));

pub unsafe fn start_join_and_delete_threads(
    threads: *const vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
) {
    for thread in rt::each(
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::begin(threads).__i,
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::end(threads).__i,
    ) {
        JoinableThread::start(*thread);
    }
    for thread in rt::each(
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::begin(threads).__i,
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::end(threads).__i,
    ) {
        JoinableThread::join(*thread);
    }
    for thread in rt::each(
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::begin(threads).__i,
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::end(threads).__i,
    ) {
        if !(*thread).is_null() {
            JoinableThread::delete(*thread);
        }
    }
}

/// Run many threads all locking on the same isolate
pub unsafe fn test_isolate_locking_stress() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    for _ in 0..n_threads {
        let p = rt::operator_new(size_of::<IsolateLockingThreadWithLocalContext>())
            as *mut IsolateLockingThreadWithLocalContext;
        IsolateLockingThreadWithLocalContext::construct(p, isolate);
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
            &raw mut threads,
            p as *mut JoinableThread,
        );
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_ISOLATE_LOCKING_STRESS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_locking_stress() {
    CcTest::construct(
        REGISTER_TEST_ISOLATE_LOCKING_STRESS.p(),
        Some(test_isolate_locking_stress),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"IsolateLockingStress".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_LOCKING_STRESS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateNestedLockingThread {
    pub base: JoinableThread,
    pub isolate: *mut Isolate,
}

impl IsolateNestedLockingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::construct(this as *mut JoinableThread, c"IsolateNestedLocking".as_ptr());
        (*this).base.vptr = rt::table!(ISOLATE_NESTED_LOCKING_THREAD_VTABLE);
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(lock = Locker::construct((*this).isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        rt::object!(
            local_context = LocalContext::construct_with_isolate(
                (*this).isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        {
            rt::object!(another_lock = Locker::construct((*this).isolate));
            calc_fib_and_check(LocalContext::local(local_context));
        }
        {
            rt::object!(another_lock = Locker::construct((*this).isolate));
            calc_fib_and_check(LocalContext::local(local_context));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateNestedLockingThreadVtable {
    pub destroy: unsafe fn(*mut IsolateNestedLockingThread),
    pub delete: unsafe fn(*mut IsolateNestedLockingThread),
    pub run: unsafe fn(*mut IsolateNestedLockingThread),
}

pub static ISOLATE_NESTED_LOCKING_THREAD_VTABLE: rt::Const<(rt::VTable<IsolateNestedLockingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsolateNestedLockingThreadVtable {
            destroy: IsolateNestedLockingThread::destroy,
            delete: |p0| unsafe {
                IsolateNestedLockingThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: IsolateNestedLockingThread::run,
        },
    },));

/// Run  many threads with nested locks
pub unsafe fn test_isolate_nested_locking() {
    let n_threads: i32 = 100;
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    for _ in 0..n_threads {
        let p = rt::operator_new(size_of::<IsolateNestedLockingThread>()) as *mut IsolateNestedLockingThread;
        IsolateNestedLockingThread::construct(p, isolate);
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
            &raw mut threads,
            p as *mut JoinableThread,
        );
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_ISOLATE_NESTED_LOCKING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_nested_locking() {
    CcTest::construct(
        REGISTER_TEST_ISOLATE_NESTED_LOCKING.p(),
        Some(test_isolate_nested_locking),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"IsolateNestedLocking".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_NESTED_LOCKING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeparateIsolatesLocksNonexclusiveThread {
    pub base: JoinableThread,
    pub isolate1: *mut Isolate,
    pub isolate2: *mut Isolate,
}

impl SeparateIsolatesLocksNonexclusiveThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate1: *mut Isolate, isolate2: *mut Isolate) {
        JoinableThread::construct(this as *mut JoinableThread, c"SeparateIsolatesLocksNonexclusiveThread".as_ptr());
        (*this).base.vptr = rt::table!(SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE_THREAD_VTABLE);
        (*this).isolate1 = isolate1;
        (*this).isolate2 = isolate2;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(lock = Locker::construct((*this).isolate1));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate1));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate1));
        rt::object!(
            local_context = LocalContext::construct_with_isolate(
                (*this).isolate1,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        rt::object!(thread_b = IsolateLockingThreadWithLocalContext::construct((*this).isolate2));
        JoinableThread::start(thread_b as *mut JoinableThread);
        calc_fib_and_check(LocalContext::local(local_context));
        JoinableThread::join(thread_b as *mut JoinableThread);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeparateIsolatesLocksNonexclusiveThreadVtable {
    pub destroy: unsafe fn(*mut SeparateIsolatesLocksNonexclusiveThread),
    pub delete: unsafe fn(*mut SeparateIsolatesLocksNonexclusiveThread),
    pub run: unsafe fn(*mut SeparateIsolatesLocksNonexclusiveThread),
}

pub static SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE_THREAD_VTABLE: rt::Const<(
    rt::VTable<SeparateIsolatesLocksNonexclusiveThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SeparateIsolatesLocksNonexclusiveThreadVtable {
        destroy: SeparateIsolatesLocksNonexclusiveThread::destroy,
        delete: |p0| unsafe {
            SeparateIsolatesLocksNonexclusiveThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: SeparateIsolatesLocksNonexclusiveThread::run,
    },
},));

/// Run parallel threads that lock and access different isolates in parallel
pub unsafe fn test_separate_isolates_locks_nonexclusive() {
    let n_threads: i32 = 100;
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate1 = Isolate::make(create_params);
    let isolate2 = Isolate::make(create_params);
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    for _ in 0..n_threads {
        let p = rt::operator_new(size_of::<SeparateIsolatesLocksNonexclusiveThread>())
            as *mut SeparateIsolatesLocksNonexclusiveThread;
        SeparateIsolatesLocksNonexclusiveThread::construct(p, isolate1, isolate2);
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
            &raw mut threads,
            p as *mut JoinableThread,
        );
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::dispose(isolate2);
    Isolate::dispose(isolate1);
}

pub static REGISTER_TEST_SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_separate_isolates_locks_nonexclusive() {
    CcTest::construct(
        REGISTER_TEST_SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE.p(),
        Some(test_separate_isolates_locks_nonexclusive),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"SeparateIsolatesLocksNonexclusive".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockIsolateAndCalculateFibSharedContextThread {
    pub base: JoinableThread,
    pub isolate: *mut Isolate,
    pub context: Persistent<Context>,
}

impl LockIsolateAndCalculateFibSharedContextThread {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const LockIsolateAndCalculateFibSharedContextThreadVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(LOCK_ISOLATE_AND_CALCULATE_FIB_SHARED_CONTEXT_THREAD_VTABLE);
        Persistent::<Context>::destroy(&raw mut (*this).context);
        JoinableThread::destroy(this as *mut JoinableThread);
    }
}

rt::forward!(LockIsolateAndCalculateFibSharedContextThread as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl LockIsolateAndCalculateFibSharedContextThread {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        JoinableThread::construct(this as *mut JoinableThread, c"LockIsolateAndCalculateFibThread".as_ptr());
        (*this).base.vptr = rt::table!(LOCK_ISOLATE_AND_CALCULATE_FIB_SHARED_CONTEXT_THREAD_VTABLE);
        (*this).isolate = isolate;
        (*this).context = Persistent::<Context>::with_isolate(isolate, context);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(lock = Locker::construct((*this).isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
        rt::object!(context_scope = ContextScope::construct(context));
        calc_fib_and_check(context);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockIsolateAndCalculateFibSharedContextThreadVtable {
    pub destroy: unsafe fn(*mut LockIsolateAndCalculateFibSharedContextThread),
    pub delete: unsafe fn(*mut LockIsolateAndCalculateFibSharedContextThread),
    pub run: unsafe fn(*mut LockIsolateAndCalculateFibSharedContextThread),
}

impl rt::Destroy for LockIsolateAndCalculateFibSharedContextThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockIsolateAndCalculateFibSharedContextThread) {
        LockIsolateAndCalculateFibSharedContextThread::destroy(this)
    }
}

pub static LOCK_ISOLATE_AND_CALCULATE_FIB_SHARED_CONTEXT_THREAD_VTABLE: rt::Const<(
    rt::VTable<LockIsolateAndCalculateFibSharedContextThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LockIsolateAndCalculateFibSharedContextThreadVtable {
        destroy: LockIsolateAndCalculateFibSharedContextThread::destroy,
        delete: |p0| unsafe {
            LockIsolateAndCalculateFibSharedContextThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: LockIsolateAndCalculateFibSharedContextThread::run,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockerUnlockerThread {
    pub base: JoinableThread,
    pub isolate: *mut Isolate,
}

impl LockerUnlockerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::construct(this as *mut JoinableThread, c"LockerUnlockerThread".as_ptr());
        (*this).base.vptr = rt::table!(LOCKER_UNLOCKER_THREAD_VTABLE);
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        Isolate::discard_thread_specific_metadata((*this).isolate); // No-op
        {
            rt::object!(lock = Locker::construct((*this).isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = Context::make(
                (*this).isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::object!(context_scope = ContextScope::construct(context));
                calc_fib_and_check(context);
            }
            {
                rt::object!(
                    thread = LockIsolateAndCalculateFibSharedContextThread::construct((*this).isolate, context)
                );
                Isolate::exit((*this).isolate);
                rt::object!(unlocker = Unlocker::construct((*this).isolate));
                JoinableThread::start(thread as *mut JoinableThread);
                JoinableThread::join(thread as *mut JoinableThread);
            }
            Isolate::enter((*this).isolate);
            {
                rt::object!(context_scope = ContextScope::construct(context));
                calc_fib_and_check(context);
            }
        }
        Isolate::discard_thread_specific_metadata((*this).isolate);
        Isolate::discard_thread_specific_metadata((*this).isolate); // No-op
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockerUnlockerThreadVtable {
    pub destroy: unsafe fn(*mut LockerUnlockerThread),
    pub delete: unsafe fn(*mut LockerUnlockerThread),
    pub run: unsafe fn(*mut LockerUnlockerThread),
}

pub static LOCKER_UNLOCKER_THREAD_VTABLE: rt::Const<(rt::VTable<LockerUnlockerThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LockerUnlockerThreadVtable {
            destroy: LockerUnlockerThread::destroy,
            delete: |p0| unsafe {
                LockerUnlockerThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LockerUnlockerThread::run,
        },
    },));

/// Use unlocker inside of a Locker, multiple threads.
pub unsafe fn test_locker_unlocker() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    for _ in 0..n_threads {
        let p = rt::operator_new(size_of::<LockerUnlockerThread>()) as *mut LockerUnlockerThread;
        LockerUnlockerThread::construct(p, isolate);
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
            &raw mut threads,
            p as *mut JoinableThread,
        );
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_LOCKER_UNLOCKER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_locker_unlocker() {
    CcTest::construct(
        REGISTER_TEST_LOCKER_UNLOCKER.p(),
        Some(test_locker_unlocker),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockerUnlocker".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCKER_UNLOCKER.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockTwiceAndUnlockThread {
    pub base: JoinableThread,
    pub isolate: *mut Isolate,
}

impl LockTwiceAndUnlockThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        JoinableThread::construct(this as *mut JoinableThread, c"LockTwiceAndUnlockThread".as_ptr());
        (*this).base.vptr = rt::table!(LOCK_TWICE_AND_UNLOCK_THREAD_VTABLE);
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(lock = Locker::construct((*this).isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
        let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
        let context = Context::make(
            (*this).isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        {
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        {
            rt::object!(second_lock = Locker::construct((*this).isolate));
            {
                rt::object!(
                    thread = LockIsolateAndCalculateFibSharedContextThread::construct((*this).isolate, context)
                );
                Isolate::exit((*this).isolate);
                rt::object!(unlocker = Unlocker::construct((*this).isolate));
                JoinableThread::start(thread as *mut JoinableThread);
                JoinableThread::join(thread as *mut JoinableThread);
            }
        }
        Isolate::enter((*this).isolate);
        {
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockTwiceAndUnlockThreadVtable {
    pub destroy: unsafe fn(*mut LockTwiceAndUnlockThread),
    pub delete: unsafe fn(*mut LockTwiceAndUnlockThread),
    pub run: unsafe fn(*mut LockTwiceAndUnlockThread),
}

pub static LOCK_TWICE_AND_UNLOCK_THREAD_VTABLE: rt::Const<(rt::VTable<LockTwiceAndUnlockThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LockTwiceAndUnlockThreadVtable {
            destroy: LockTwiceAndUnlockThread::destroy,
            delete: |p0| unsafe {
                LockTwiceAndUnlockThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LockTwiceAndUnlockThread::run,
        },
    },));

/// Use Unlocker inside two Lockers.
pub unsafe fn test_lock_twice_and_unlock() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    for _ in 0..n_threads {
        let p = rt::operator_new(size_of::<LockTwiceAndUnlockThread>()) as *mut LockTwiceAndUnlockThread;
        LockTwiceAndUnlockThread::construct(p, isolate);
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
            &raw mut threads,
            p as *mut JoinableThread,
        );
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_LOCK_TWICE_AND_UNLOCK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_twice_and_unlock() {
    CcTest::construct(
        REGISTER_TEST_LOCK_TWICE_AND_UNLOCK.p(),
        Some(test_lock_twice_and_unlock),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockTwiceAndUnlock".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_TWICE_AND_UNLOCK.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockAndUnlockDifferentIsolatesThread {
    pub base: JoinableThread,
    pub isolate1: *mut Isolate,
    pub isolate2: *mut Isolate,
}

impl LockAndUnlockDifferentIsolatesThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate1: *mut Isolate, isolate2: *mut Isolate) {
        JoinableThread::construct(this as *mut JoinableThread, c"LockAndUnlockDifferentIsolatesThread".as_ptr());
        (*this).base.vptr = rt::table!(LOCK_AND_UNLOCK_DIFFERENT_ISOLATES_THREAD_VTABLE);
        (*this).isolate1 = isolate1;
        (*this).isolate2 = isolate2;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::scoped!(unique_ptr<LockIsolateAndCalculateFibSharedContextThread, default_delete<LockIsolateAndCalculateFibSharedContextThread>>, thread = unique_ptr::<LockIsolateAndCalculateFibSharedContextThread, default_delete<LockIsolateAndCalculateFibSharedContextThread>>::new());
        rt::object!(lock1 = Locker::construct((*this).isolate1));
        check!(Locker::is_locked((*this).isolate1), c"v8::Locker::IsLocked(isolate1_)");
        check!(!Locker::is_locked((*this).isolate2), c"!v8::Locker::IsLocked(isolate2_)");
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate1));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate1));
            let context1 = Context::make(
                (*this).isolate1,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::object!(context_scope = ContextScope::construct(context1));
                calc_fib_and_check(context1);
            }
            let p = rt::operator_new(size_of::<LockIsolateAndCalculateFibSharedContextThread>())
                as *mut LockIsolateAndCalculateFibSharedContextThread;
            LockIsolateAndCalculateFibSharedContextThread::construct(p, (*this).isolate1, context1);
            unique_ptr::<
                LockIsolateAndCalculateFibSharedContextThread,
                default_delete<LockIsolateAndCalculateFibSharedContextThread>,
            >::reset_ptr::<(), (), ()>(&raw mut thread, p);
        }
        {
            rt::object!(unlock1 = Unlocker::construct((*this).isolate1));
            rt::object!(lock2 = Locker::construct((*this).isolate2));
            check!(!Locker::is_locked((*this).isolate1), c"!v8::Locker::IsLocked(isolate1_)");
            check!(Locker::is_locked((*this).isolate2), c"v8::Locker::IsLocked(isolate2_)");
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate2));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate2));
            let context2 = Context::make(
                (*this).isolate2,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            {
                rt::object!(context_scope = ContextScope::construct(context2));
                calc_fib_and_check(context2);
            }
            check!(!Locker::is_locked((*this).isolate1), c"!v8::Locker::IsLocked(isolate1_)");
            check!(Locker::is_locked((*this).isolate2), c"v8::Locker::IsLocked(isolate2_)");
            rt::object!(context_scope = ContextScope::construct(context2));
            JoinableThread::start(thread.arrow() as *mut JoinableThread);
            calc_fib_and_check(context2);
            JoinableThread::join(thread.arrow() as *mut JoinableThread);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockAndUnlockDifferentIsolatesThreadVtable {
    pub destroy: unsafe fn(*mut LockAndUnlockDifferentIsolatesThread),
    pub delete: unsafe fn(*mut LockAndUnlockDifferentIsolatesThread),
    pub run: unsafe fn(*mut LockAndUnlockDifferentIsolatesThread),
}

impl rt::Destroy for LockAndUnlockDifferentIsolatesThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockAndUnlockDifferentIsolatesThread) {
        LockAndUnlockDifferentIsolatesThread::destroy(this)
    }
}

pub static LOCK_AND_UNLOCK_DIFFERENT_ISOLATES_THREAD_VTABLE: rt::Const<(
    rt::VTable<LockAndUnlockDifferentIsolatesThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LockAndUnlockDifferentIsolatesThreadVtable {
        destroy: LockAndUnlockDifferentIsolatesThread::destroy,
        delete: |p0| unsafe {
            LockAndUnlockDifferentIsolatesThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: LockAndUnlockDifferentIsolatesThread::run,
    },
},));

/// Lock two isolates and unlock one of them.
pub unsafe fn test_lock_and_unlock_different_isolates() {
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate1 = Isolate::make(create_params);
    let isolate2 = Isolate::make(create_params);
    rt::object!(thread = LockAndUnlockDifferentIsolatesThread::construct(isolate1, isolate2));
    JoinableThread::start(thread as *mut JoinableThread);
    JoinableThread::join(thread as *mut JoinableThread);
    Isolate::dispose(isolate2);
    Isolate::dispose(isolate1);
}

pub static REGISTER_TEST_LOCK_AND_UNLOCK_DIFFERENT_ISOLATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_and_unlock_different_isolates() {
    CcTest::construct(
        REGISTER_TEST_LOCK_AND_UNLOCK_DIFFERENT_ISOLATES.p(),
        Some(test_lock_and_unlock_different_isolates),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockAndUnlockDifferentIsolates".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_AND_UNLOCK_DIFFERENT_ISOLATES.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockThread {
    pub base: JoinableThread,
    pub isolate: *mut Isolate,
    pub context: Persistent<Context>,
}

impl LockUnlockLockThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(LOCK_UNLOCK_LOCK_THREAD_VTABLE);
        Persistent::<Context>::destroy(&raw mut (*this).context);
        JoinableThread::destroy(this as *mut JoinableThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, context: Local<Context>) {
        JoinableThread::construct(this as *mut JoinableThread, c"LockUnlockLockThread".as_ptr());
        (*this).base.vptr = rt::table!(LOCK_UNLOCK_LOCK_THREAD_VTABLE);
        (*this).isolate = isolate;
        (*this).context = Persistent::<Context>::with_isolate(isolate, context);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(lock1 = Locker::construct((*this).isolate));
        check!(Locker::is_locked((*this).isolate), c"v8::Locker::IsLocked(isolate_)");
        check!(!Locker::is_locked(CcTest::isolate()), c"!v8::Locker::IsLocked(CcTest::isolate())");
        {
            let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        {
            rt::object!(unlock1 = Unlocker::construct((*this).isolate));
            check!(!Locker::is_locked((*this).isolate), c"!v8::Locker::IsLocked(isolate_)");
            check!(!Locker::is_locked(CcTest::isolate()), c"!v8::Locker::IsLocked(CcTest::isolate())");
            {
                rt::object!(lock2 = Locker::construct((*this).isolate));
                let _isolate_scope = rt::scoped(IsolateScope::new((*this).isolate));
                let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
                check!(Locker::is_locked((*this).isolate), c"v8::Locker::IsLocked(isolate_)");
                check!(!Locker::is_locked(CcTest::isolate()), c"!v8::Locker::IsLocked(CcTest::isolate())");
                let context = Local::<Context>::make_persistent_base((*this).isolate, &raw const (*this).context.base);
                rt::object!(context_scope = ContextScope::construct(context));
                calc_fib_and_check(context);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockThreadVtable {
    pub destroy: unsafe fn(*mut LockUnlockLockThread),
    pub delete: unsafe fn(*mut LockUnlockLockThread),
    pub run: unsafe fn(*mut LockUnlockLockThread),
}

pub static LOCK_UNLOCK_LOCK_THREAD_VTABLE: rt::Const<(rt::VTable<LockUnlockLockThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LockUnlockLockThreadVtable {
            destroy: LockUnlockLockThread::destroy,
            delete: |p0| unsafe {
                LockUnlockLockThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LockUnlockLockThread::run,
        },
    },));

/// Locker inside an Unlocker inside a Locker.
pub unsafe fn test_lock_unlock_lock_multithreaded() {
    let n_threads: i32 = 100;
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    {
        rt::object!(locker_ = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        for _ in 0..n_threads {
            let p = rt::operator_new(size_of::<LockUnlockLockThread>()) as *mut LockUnlockLockThread;
            LockUnlockLockThread::construct(p, isolate, context);
            vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
                &raw mut threads,
                p as *mut JoinableThread,
            );
        }
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::dispose(isolate);
}

pub static REGISTER_TEST_LOCK_UNLOCK_LOCK_MULTITHREADED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_unlock_lock_multithreaded() {
    CcTest::construct(
        REGISTER_TEST_LOCK_UNLOCK_LOCK_MULTITHREADED.p(),
        Some(test_lock_unlock_lock_multithreaded),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockUnlockLockMultithreaded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_UNLOCK_LOCK_MULTITHREADED.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockDefaultIsolateThread {
    pub base: JoinableThread,
    pub context: Persistent<Context>,
}

impl LockUnlockLockDefaultIsolateThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_THREAD_VTABLE);
        Persistent::<Context>::destroy(&raw mut (*this).context);
        JoinableThread::destroy(this as *mut JoinableThread);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, context: Local<Context>) {
        JoinableThread::construct(this as *mut JoinableThread, c"LockUnlockLockDefaultIsolateThread".as_ptr());
        (*this).base.vptr = rt::table!(LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_THREAD_VTABLE);
        (*this).context = Persistent::<Context>::with_isolate(CcTest::isolate(), context);
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(lock1 = Locker::construct(CcTest::isolate()));
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(CcTest::isolate()));
            let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
            let context = Local::<Context>::make_persistent_base(CcTest::isolate(), &raw const (*this).context.base);
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        {
            rt::object!(unlock1 = Unlocker::construct(CcTest::isolate()));
            {
                rt::object!(lock2 = Locker::construct(CcTest::isolate()));
                let _isolate_scope = rt::scoped(IsolateScope::new(CcTest::isolate()));
                let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
                let context =
                    Local::<Context>::make_persistent_base(CcTest::isolate(), &raw const (*this).context.base);
                rt::object!(context_scope = ContextScope::construct(context));
                calc_fib_and_check(context);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockDefaultIsolateThreadVtable {
    pub destroy: unsafe fn(*mut LockUnlockLockDefaultIsolateThread),
    pub delete: unsafe fn(*mut LockUnlockLockDefaultIsolateThread),
    pub run: unsafe fn(*mut LockUnlockLockDefaultIsolateThread),
}

pub static LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_THREAD_VTABLE: rt::Const<(
    rt::VTable<LockUnlockLockDefaultIsolateThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LockUnlockLockDefaultIsolateThreadVtable {
        destroy: LockUnlockLockDefaultIsolateThread::destroy,
        delete: |p0| unsafe {
            LockUnlockLockDefaultIsolateThread::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        run: LockUnlockLockDefaultIsolateThread::run,
    },
},));

/// Locker inside an Unlocker inside a Locker for default isolate.
pub unsafe fn test_lock_unlock_lock_default_isolate_multithreaded() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    Isolate::exit(CcTest::isolate());
    {
        rt::object!(locker_ = Locker::construct(CcTest::isolate()));
        let _isolate_scope = rt::scoped(IsolateScope::new(CcTest::isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
        let context = Context::make(
            CcTest::isolate(),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        for _ in 0..n_threads {
            let p = rt::operator_new(size_of::<LockUnlockLockDefaultIsolateThread>())
                as *mut LockUnlockLockDefaultIsolateThread;
            LockUnlockLockDefaultIsolateThread::construct(p, context);
            vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
                &raw mut threads,
                p as *mut JoinableThread,
            );
        }
    }
    start_join_and_delete_threads(&raw const threads);
    Isolate::enter(CcTest::isolate());
}

pub static REGISTER_TEST_LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_MULTITHREADED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_unlock_lock_default_isolate_multithreaded() {
    CcTest::construct(
        REGISTER_TEST_LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_MULTITHREADED.p(),
        Some(test_lock_unlock_lock_default_isolate_multithreaded),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"LockUnlockLockDefaultIsolateMultithreaded".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_MULTITHREADED.p());
}

pub unsafe fn test_regress1433() {
    for _ in 0..10i32 {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        {
            rt::object!(lock = Locker::construct(isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            let source = v8_str(c"1+1".as_ptr());
            let script = MaybeLocal::<Script>::to_local_checked(&mut Script::compile(
                context,
                source,
                std::ptr::null_mut::<ScriptOrigin>(),
            ));
            let result = MaybeLocal::<Value>::to_local_checked(&mut Script::run(
                Local::<Script>::arrow(&raw const script),
                context,
            ));
            rt::object!(utf8 = Utf8Value::construct(isolate, result));
        }
        Isolate::dispose(isolate);
    }
}

pub static REGISTER_TEST_REGRESS1433: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress1433() {
    CcTest::construct(
        REGISTER_TEST_REGRESS1433.p(),
        Some(test_regress1433),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"Regress1433".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS1433.p());
}

pub static SIMPLE_EXTENSION_SOURCE: rt::Global<*const i8> =
    rt::Global::new(c"(function Foo() {  return 4;})() ".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGenesisThread {
    pub base: JoinableThread,
    pub count: i32,
    pub extension_names: *mut *const i8,
}

impl IsolateGenesisThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JoinableThread::destroy(this as *mut JoinableThread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, count: i32, extension_names: *mut *const i8) {
        JoinableThread::construct(this as *mut JoinableThread, c"IsolateGenesisThread".as_ptr());
        (*this).base.vptr = rt::table!(ISOLATE_GENESIS_THREAD_VTABLE);
        (*this).count = count;
        (*this).extension_names = extension_names;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(create_params = CreateParams::construct());
        (*create_params).array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let mut extensions = ExtensionConfiguration::with_name_count((*this).count, (*this).extension_names);
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            Context::make(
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
        Isolate::dispose(isolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGenesisThreadVtable {
    pub destroy: unsafe fn(*mut IsolateGenesisThread),
    pub delete: unsafe fn(*mut IsolateGenesisThread),
    pub run: unsafe fn(*mut IsolateGenesisThread),
}

pub static ISOLATE_GENESIS_THREAD_VTABLE: rt::Const<(rt::VTable<IsolateGenesisThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsolateGenesisThreadVtable {
            destroy: IsolateGenesisThread::destroy,
            delete: |p0| unsafe {
                IsolateGenesisThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: IsolateGenesisThread::run,
        },
    },));

/// Test installing extensions in separate isolates concurrently.
/// http://code.google.com/p/v8/issues/detail?id=1821
pub unsafe fn test_extensions_registration() {
    let n_threads: i32 = 40;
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
        register_extension(make_unique(name, *SIMPLE_EXTENSION_SOURCE.p(), 0, std::ptr::null_mut::<*const i8>(), -1));
    }
    rt::scoped!(
        vector<*mut JoinableThread, allocator<*mut JoinableThread>>,
        threads = vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::new()
    );
    vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::reserve(&raw mut threads, n_threads as usize);
    for _ in 0..n_threads {
        let p = rt::operator_new(size_of::<IsolateGenesisThread>()) as *mut IsolateGenesisThread;
        IsolateGenesisThread::construct(p, 8, &raw mut extension_names as *mut *const i8);
        vector::<*mut JoinableThread, allocator<*mut JoinableThread>>::push_back_move(
            &raw mut threads,
            p as *mut JoinableThread,
        );
    }
    start_join_and_delete_threads(&raw const threads);
}

pub static REGISTER_TEST_EXTENSIONS_REGISTRATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extensions_registration() {
    CcTest::construct(
        REGISTER_TEST_EXTENSIONS_REGISTRATION.p(),
        Some(test_extensions_registration),
        c"../../test/cctest/test-lockers.cc".as_ptr(),
        c"ExtensionsRegistration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTENSIONS_REGISTRATION.p());
}
