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

use std::ptr;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::{CreateParams, Isolate, IsolateScope};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_locker::{Locker, Unlocker};
use crate::include::v8_object::SideEffectType;
use crate::include::v8_persistent_handle::Persistent;
use crate::include::v8_primitive::Utf8Value;
use crate::include::v8_script::Script;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::vector::vector;
use crate::src::api::api::{register_extension, validate_callback_info_value};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::sandbox::sandboxable_thread::SandboxableThread;
use crate::test_::cctest::cctest::{CcTest, LocalContext, compile_run_str, v8_str};
use crate::test_::shared::copies::lib::memory::make_unique;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizeCodeThread {
    pub base: SandboxableThread,
    pub isolate: Ptr<Isolate>,
    pub context: Persistent<Context>,
    /// The code that triggers the deoptimization.
    pub source: Ptr<i8>,
}

rt::derives!(DeoptimizeCodeThread, base: SandboxableThread);

impl DeoptimizeCodeThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_CODE_THREAD_VTABLE));
        self.context.destroy();
        SandboxableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Local<Context>, trigger: Ptr<i8>) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"DeoptimizeCodeThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(DEOPTIMIZE_CODE_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Persistent::with_isolate(isolate, context);
        self.m().source = trigger;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(locker = Locker::construct(self.isolate));
        self.isolate.enter();
        {
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
            let context = Local::make_persistent_base(self.isolate, self.context.base.p());
            rt::object!(context_scope = ContextScope::construct(context));
            // This code triggers deoptimization of some function that will be
            // used in a different thread.
            compile_run_str(self.source);
        }
        self.isolate.exit();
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
    unsafe fn destroy(this: *mut DeoptimizeCodeThread) { DeoptimizeCodeThread::destroy(&*this) }
}

pub static DEOPTIMIZE_CODE_THREAD_VTABLE: rt::Const<(rt::VTable<DeoptimizeCodeThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeoptimizeCodeThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
        },
    },));

pub unsafe fn unlock_for_deoptimization(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    // Gets the pointer to the thread that will trigger the deoptimization of the
    // code.
    let deoptimizer = isolate.get_data(0).cast::<DeoptimizeCodeThread>();
    {
        // Exits and unlocks the isolate.
        isolate.exit();
        rt::object!(unlocker = Unlocker::construct(isolate));
        // Starts the deoptimizing thread.
        check!(deoptimizer.start(), c"deoptimizer->Start()");
        // Waits for deoptimization to finish.
        deoptimizer.join();
    }
    // The deoptimizing thread has finished its work, and the isolate
    // will now be used by the current thread.
    isolate.enter();
}

pub unsafe fn unlock_for_deoptimization_plain(p0: *const FunctionCallbackInfo<Value>) {
    unlock_for_deoptimization(Ptr::new(p0))
}

pub unsafe fn unlock_for_deoptimization_if_ready(info: Ptr<FunctionCallbackInfo<Value>>) {
    check!(validate_callback_info_value(info), c"i::ValidateCallbackInfo(info)");
    let isolate = info.get_isolate();
    let ready_to_deoptimize = isolate.get_data(1).cast::<bool>();
    if *ready_to_deoptimize {
        // The test should enter here only once, so put the flag back to false.
        *ready_to_deoptimize.m() = false;
        // Gets the pointer to the thread that will trigger the deoptimization of
        // the code.
        let deoptimizer = isolate.get_data(0).cast::<DeoptimizeCodeThread>();
        {
            // Exits and unlocks the thread.
            isolate.exit();
            rt::object!(unlocker = Unlocker::construct(isolate));
            // Starts the thread that deoptimizes the function.
            check!(deoptimizer.start(), c"deoptimizer->Start()");
            // Waits for the deoptimizing thread to finish.
            deoptimizer.join();
        }
        // The deoptimizing thread has finished its work, and the isolate
        // will now be used by the current thread.
        isolate.enter();
    }
}

pub unsafe fn unlock_for_deoptimization_if_ready_plain(p0: *const FunctionCallbackInfo<Value>) {
    unlock_for_deoptimization_if_ready(Ptr::new(p0))
}

pub unsafe fn test_lazy_deoptimization_multithread() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let trigger_deopt = c"obj = { y: 0, x: 1 };".p();
        // We use the isolate to pass arguments to the unlock_for_deoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::object!(deoptimize_thread = DeoptimizeCodeThread::construct(isolate, context, trigger_deopt));
        isolate.set_data(0, deoptimize_thread.cast());
        rt::object!(context_scope = ContextScope::construct(context));
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::make(
            isolate,
            Some(unlock_for_deoptimization_plain),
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
        let fun = Ptr::to(&mut fun_templ.get_function(context)).to_local_checked();
        check!(
            Ptr::to(&mut context.global().set(
                context,
                Local::from_local(v8_str(c"unlock_for_deoptimization".p())),
                Local::from_local_function(fun)
            ))
            .from_just_move(),
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized in another
        // thread.
        compile_run_str(c"var b = false; var obj = { x: 1 };function f() { g(); return obj.x; }function g() { if (b) { unlock_for_deoptimization(); } }%NeverOptimizeFunction(g);%PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f);f();".p());
        // Trigger the unlocking.
        let v = compile_run_str(c"b = true; f();".p());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. If the replacement did not happen on this
        // thread's stack, then the test will fail here.
        check!(v.is_number(), c"v->IsNumber()");
        check_eq!(
            1,
            rt::f64_to_i32(Ptr::to(&mut v.number_value(context)).from_just_move()),
            c"1 == static_cast<int>(v->NumberValue(context).FromJust())"
        );
    }
    isolate.dispose();
}

pub static REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lazy_deoptimization_multithread() {
    REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD.p().construct(
        Some(test_lazy_deoptimization_multithread),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LazyDeoptimizationMultithread".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD.p());
}

pub unsafe fn test_lazy_deoptimization_multithread_with_natives() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let trigger_deopt = c"%DeoptimizeFunction(f);".p();
        // We use the isolate to pass arguments to the unlock_for_deoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::object!(deoptimize_thread = DeoptimizeCodeThread::construct(isolate, context, trigger_deopt));
        isolate.set_data(0, deoptimize_thread.cast());
        let mut ready_to_deopt = false;
        isolate.set_data(1, ready_to_deopt.p().cast());
        rt::object!(context_scope = ContextScope::construct(context));
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::make(
            isolate,
            Some(unlock_for_deoptimization_if_ready_plain),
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
        let fun = Ptr::to(&mut fun_templ.get_function(context)).to_local_checked();
        check!(
            Ptr::to(&mut context.global().set(
                context,
                Local::from_local(v8_str(c"unlock_for_deoptimization".p())),
                Local::from_local_function(fun)
            ))
            .from_just_move(),
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized in another
        // thread.
        compile_run_str(c"var obj = { x: 1 };function f() { g(); return obj.x;}function g() {   unlock_for_deoptimization(); }%NeverOptimizeFunction(g);%PrepareFunctionForOptimization(f);f(); f(); %OptimizeFunctionOnNextCall(f);".p());
        // Trigger the unlocking.
        ready_to_deopt = true;
        isolate.set_data(1, ready_to_deopt.p().cast());
        let v = compile_run_str(c"f();".p());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. Otherwise, the test will fail here.
        check!(v.is_number(), c"v->IsNumber()");
        check_eq!(
            1,
            rt::f64_to_i32(Ptr::to(&mut v.number_value(context)).from_just_move()),
            c"1 == static_cast<int>(v->NumberValue(context).FromJust())"
        );
    }
    isolate.dispose();
}

pub static REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD_WITH_NATIVES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lazy_deoptimization_multithread_with_natives() {
    REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD_WITH_NATIVES.p().construct(
        Some(test_lazy_deoptimization_multithread_with_natives),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LazyDeoptimizationMultithreadWithNatives".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LAZY_DEOPTIMIZATION_MULTITHREAD_WITH_NATIVES.p());
}

pub unsafe fn test_eager_deoptimization_multithread() {
    V8_FLAGS.allow_natives_syntax.set(true);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        let trigger_deopt = c"f({y: 0, x: 1});".p();
        // We use the isolate to pass arguments to the unlock_for_deoptimization
        // function. Namely, we pass a pointer to the deoptimizing thread.
        rt::object!(deoptimize_thread = DeoptimizeCodeThread::construct(isolate, context, trigger_deopt));
        isolate.set_data(0, deoptimize_thread.cast());
        let mut ready_to_deopt = false;
        isolate.set_data(1, ready_to_deopt.p().cast());
        rt::object!(context_scope = ContextScope::construct(context));
        // Create the function templace for C++ code that is invoked from
        // JavaScript code.
        let fun_templ = FunctionTemplate::make(
            isolate,
            Some(unlock_for_deoptimization_if_ready_plain),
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
        let fun = Ptr::to(&mut fun_templ.get_function(context)).to_local_checked();
        check!(
            Ptr::to(&mut context.global().set(
                context,
                Local::from_local(v8_str(c"unlock_for_deoptimization".p())),
                Local::from_local_function(fun)
            ))
            .from_just_move(),
            c"context->Global() ->Set(context, v8_str(\"unlock_for_deoptimization\"), fun) .FromJust()"
        );
        // Optimizes a function f, which will be deoptimized by another thread.
        compile_run_str(c"function f(obj) { unlock_for_deoptimization(); return obj.x; }%PrepareFunctionForOptimization(f);f({x: 1}); f({x: 1});%OptimizeFunctionOnNextCall(f);f({x: 1});".p());
        // Trigger the unlocking.
        ready_to_deopt = true;
        isolate.set_data(1, ready_to_deopt.p().cast());
        let v = compile_run_str(c"f({x: 1});".p());
        // Once the isolate has been unlocked, the thread will wait for the
        // other thread to finish its task. Once this happens, this thread
        // continues with its execution, that is, with the execution of the
        // function g, which then returns to f. The function f should have
        // also been deoptimized. Otherwise, the test will fail here.
        check!(v.is_number(), c"v->IsNumber()");
        check_eq!(
            1,
            rt::f64_to_i32(Ptr::to(&mut v.number_value(context)).from_just_move()),
            c"1 == static_cast<int>(v->NumberValue(context).FromJust())"
        );
    }
    isolate.dispose();
}

pub static REGISTER_TEST_EAGER_DEOPTIMIZATION_MULTITHREAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_eager_deoptimization_multithread() {
    REGISTER_TEST_EAGER_DEOPTIMIZATION_MULTITHREAD.p().construct(
        Some(test_eager_deoptimization_multithread),
        c"../../test/cctest/test-lockers.cc".p(),
        c"EagerDeoptimizationMultithread".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EAGER_DEOPTIMIZATION_MULTITHREAD.p());
}

/// Migrating an isolate
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KangarooThread {
    pub base: SandboxableThread,
    pub isolate: Ptr<Isolate>,
    pub context: Persistent<Context>,
}

rt::derives!(KangarooThread, base: SandboxableThread);

impl KangarooThread {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<KangarooThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(KANGAROO_THREAD_VTABLE));
        self.context.destroy();
        SandboxableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Local<Context>) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"KangarooThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(KANGAROO_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Persistent::with_isolate(isolate, context);
    }

    #[inline]
    pub unsafe fn run(&self) {
        {
            rt::object!(locker = Locker::construct(self.isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            let context = Local::make_persistent_base(self.isolate, self.context.base.p());
            rt::object!(context_scope = ContextScope::construct(context));
            let v = compile_run_str(c"getValue()".p());
            check!(v.is_number(), c"v->IsNumber()");
            check_eq!(
                30,
                rt::f64_to_i32(Ptr::to(&mut v.number_value(context)).from_just_move()),
                c"30 == static_cast<int>(v->NumberValue(context).FromJust())"
            );
        }
        {
            rt::object!(locker = Locker::construct(self.isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            let _scope = rt::scoped(HandleScope::new(self.isolate));
            let context = Local::make_persistent_base(self.isolate, self.context.base.p());
            rt::object!(context_scope = ContextScope::construct(context));
            let v = compile_run_str(c"getValue()".p());
            check!(v.is_number(), c"v->IsNumber()");
            check_eq!(
                30,
                rt::f64_to_i32(Ptr::to(&mut v.number_value(context)).from_just_move()),
                c"30 == static_cast<int>(v->NumberValue(context).FromJust())"
            );
        }
        self.isolate.dispose();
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
    type_info: ptr::null(),
    slots: KangarooThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
        notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
        dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
    },
},));

/// Migrates an isolate from one thread to another
pub unsafe fn test_kangaroo_isolates() {
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    rt::scoped!(unique_ptr<KangarooThread, default_delete<KangarooThread>>, thread1 = unique_ptr::<KangarooThread, default_delete<KangarooThread>>::new());
    {
        rt::object!(locker = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        compile_run_str(c"function getValue() { return 30; }".p());
        thread1.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<KangarooThread>()).cast::<KangarooThread>();
            p.construct(isolate, context);
            p
        });
    }
    check!(thread1.start(), c"thread1->Start()");
    thread1.join();
}

pub static REGISTER_TEST_KANGAROO_ISOLATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_kangaroo_isolates() {
    REGISTER_TEST_KANGAROO_ISOLATES.p().construct(
        Some(test_kangaroo_isolates),
        c"../../test/cctest/test-lockers.cc".p(),
        c"KangarooIsolates".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_KANGAROO_ISOLATES.p());
}

pub unsafe fn calc_fib_and_check(context: Local<Context>) {
    let v = compile_run_str(c"function fib(n) {  if (n <= 2) return 1;  return fib(n-1) + fib(n-2);}fib(10)".p());
    check!(v.is_number(), c"v->IsNumber()");
    check_eq!(
        55,
        rt::f64_to_i32(Ptr::to(&mut v.number_value(context)).from_just_move()),
        c"55 == static_cast<int>(v->NumberValue(context).FromJust())"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JoinableThread {
    pub vptr: Ptr<rt::Table>,
    pub name: Ptr<i8>,
    pub semaphore: Semaphore,
    pub thread: ThreadWithSemaphore,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadWithSemaphore {
    pub base: SandboxableThread,
    pub joinable_thread: Ptr<JoinableThread>,
}

rt::derives!(ThreadWithSemaphore, base: SandboxableThread);

impl ThreadWithSemaphore {
    #[inline]
    pub unsafe fn construct(&self, joinable_thread: Ptr<JoinableThread>) {
        SandboxableThread::construct(self, Ptr::to(&mut ThreadOptions::with_name(joinable_thread.name, 0)));
        self.m().vptr = Ptr::new(rt::table!(THREAD_WITH_SEMAPHORE_VTABLE));
        self.m().joinable_thread = joinable_thread;
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.joinable_thread.run();
        self.joinable_thread.semaphore.signal();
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
    pub unsafe fn construct(&self, name: Ptr<i8>) {
        self.m().vptr = Ptr::new(rt::table!(JOINABLE_THREAD_VTABLE));
        self.m().name = name;
        self.semaphore.construct(0);
        self.thread.construct(self.p());
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<JoinableThreadVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JOINABLE_THREAD_VTABLE));
        self.thread.destroy();
        self.semaphore.destroy();
    }

    #[inline]
    pub unsafe fn start(&self) {
        check!(self.thread.start(), c"thread_.Start()");
    }

    #[inline]
    pub unsafe fn join(&self) {
        self.semaphore.wait();
        self.thread.join();
    }

    #[inline(always)]
    pub unsafe fn run(&self) { ((*self.p().cast::<Ptr<JoinableThreadVtable>>()).run)(self.p().raw()) }
}

impl ThreadWithSemaphore {
    #[inline]
    pub unsafe fn destroy(&self) { SandboxableThread::destroy(self); }
}

pub static THREAD_WITH_SEMAPHORE_VTABLE: rt::Const<(rt::VTable<ThreadWithSemaphoreVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ThreadWithSemaphoreVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut SandboxableThread).dispatch() },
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
    type_info: ptr::null(),
    slots: JoinableThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateLockingThreadWithLocalContext {
    pub base: JoinableThread,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(IsolateLockingThreadWithLocalContext, base: JoinableThread);

impl IsolateLockingThreadWithLocalContext {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        JoinableThread::construct(self, c"IsolateLockingThread".p());
        self.m().vptr = Ptr::new(rt::table!(ISOLATE_LOCKING_THREAD_WITH_LOCAL_CONTEXT_VTABLE));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(locker = Locker::construct(self.isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(
            local_context = LocalContext::construct_with_isolate(self.isolate, Ptr::null(), Local::new(), Local::new())
        );
        calc_fib_and_check(local_context.local());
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
        IsolateLockingThreadWithLocalContext::destroy(&*this)
    }
}

pub static ISOLATE_LOCKING_THREAD_WITH_LOCAL_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<IsolateLockingThreadWithLocalContextVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsolateLockingThreadWithLocalContextVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

pub unsafe fn start_join_and_delete_threads(threads: Ptr<vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>>) {
    for thread in rt::each(threads.begin().__i, threads.end().__i) {
        (*thread).start();
    }
    for thread in rt::each(threads.begin().__i, threads.end().__i) {
        (*thread).join();
    }
    for thread in rt::each(threads.begin().__i, threads.end().__i) {
        if !(*thread).is_null() {
            (*thread).delete();
        }
    }
}

/// Run many threads all locking on the same isolate
pub unsafe fn test_isolate_locking_stress() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    for _ in 0..n_threads {
        threads.push_back_move(
            ({
                let p = rt::operator_new(size_of::<IsolateLockingThreadWithLocalContext>())
                    .cast::<IsolateLockingThreadWithLocalContext>();
                p.construct(isolate);
                p
            })
            .cast(),
        );
    }
    start_join_and_delete_threads(threads.p());
    isolate.dispose();
}

pub static REGISTER_TEST_ISOLATE_LOCKING_STRESS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_locking_stress() {
    REGISTER_TEST_ISOLATE_LOCKING_STRESS.p().construct(
        Some(test_isolate_locking_stress),
        c"../../test/cctest/test-lockers.cc".p(),
        c"IsolateLockingStress".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_LOCKING_STRESS.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateNestedLockingThread {
    pub base: JoinableThread,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(IsolateNestedLockingThread, base: JoinableThread);

impl IsolateNestedLockingThread {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        JoinableThread::construct(self, c"IsolateNestedLocking".p());
        self.m().vptr = Ptr::new(rt::table!(ISOLATE_NESTED_LOCKING_THREAD_VTABLE));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(lock = Locker::construct(self.isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        rt::object!(
            local_context = LocalContext::construct_with_isolate(self.isolate, Ptr::null(), Local::new(), Local::new())
        );
        {
            rt::object!(another_lock = Locker::construct(self.isolate));
            calc_fib_and_check(local_context.local());
        }
        rt::object!(another_lock = Locker::construct(self.isolate));
        calc_fib_and_check(local_context.local());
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
        type_info: ptr::null(),
        slots: IsolateNestedLockingThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Run  many threads with nested locks
pub unsafe fn test_isolate_nested_locking() {
    let n_threads: i32 = 100;
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    for _ in 0..n_threads {
        threads.push_back_move(
            ({
                let p = rt::operator_new(size_of::<IsolateNestedLockingThread>()).cast::<IsolateNestedLockingThread>();
                p.construct(isolate);
                p
            })
            .cast(),
        );
    }
    start_join_and_delete_threads(threads.p());
    isolate.dispose();
}

pub static REGISTER_TEST_ISOLATE_NESTED_LOCKING: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_isolate_nested_locking() {
    REGISTER_TEST_ISOLATE_NESTED_LOCKING.p().construct(
        Some(test_isolate_nested_locking),
        c"../../test/cctest/test-lockers.cc".p(),
        c"IsolateNestedLocking".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ISOLATE_NESTED_LOCKING.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeparateIsolatesLocksNonexclusiveThread {
    pub base: JoinableThread,
    pub isolate1: Ptr<Isolate>,
    pub isolate2: Ptr<Isolate>,
}

rt::derives!(SeparateIsolatesLocksNonexclusiveThread, base: JoinableThread);

impl SeparateIsolatesLocksNonexclusiveThread {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate1: Ptr<Isolate>, isolate2: Ptr<Isolate>) {
        JoinableThread::construct(self, c"SeparateIsolatesLocksNonexclusiveThread".p());
        self.m().vptr = Ptr::new(rt::table!(SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE_THREAD_VTABLE));
        self.m().isolate1 = isolate1;
        self.m().isolate2 = isolate2;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(lock = Locker::construct(self.isolate1));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate1));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate1));
        rt::object!(
            local_context =
                LocalContext::construct_with_isolate(self.isolate1, Ptr::null(), Local::new(), Local::new())
        );
        rt::object!(thread_b = IsolateLockingThreadWithLocalContext::construct(self.isolate2));
        thread_b.start();
        calc_fib_and_check(local_context.local());
        thread_b.join();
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
    type_info: ptr::null(),
    slots: SeparateIsolatesLocksNonexclusiveThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

/// Run parallel threads that lock and access different isolates in parallel
pub unsafe fn test_separate_isolates_locks_nonexclusive() {
    let n_threads: i32 = 100;
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate1 = Isolate::make(create_params);
    let isolate2 = Isolate::make(create_params);
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    for _ in 0..n_threads {
        threads.push_back_move(
            ({
                let p = rt::operator_new(size_of::<SeparateIsolatesLocksNonexclusiveThread>())
                    .cast::<SeparateIsolatesLocksNonexclusiveThread>();
                p.construct(isolate1, isolate2);
                p
            })
            .cast(),
        );
    }
    start_join_and_delete_threads(threads.p());
    isolate2.dispose();
    isolate1.dispose();
}

pub static REGISTER_TEST_SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_separate_isolates_locks_nonexclusive() {
    REGISTER_TEST_SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE.p().construct(
        Some(test_separate_isolates_locks_nonexclusive),
        c"../../test/cctest/test-lockers.cc".p(),
        c"SeparateIsolatesLocksNonexclusive".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SEPARATE_ISOLATES_LOCKS_NONEXCLUSIVE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockIsolateAndCalculateFibSharedContextThread {
    pub base: JoinableThread,
    pub isolate: Ptr<Isolate>,
    pub context: Persistent<Context>,
}

rt::derives!(LockIsolateAndCalculateFibSharedContextThread, base: JoinableThread);

impl LockIsolateAndCalculateFibSharedContextThread {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<LockIsolateAndCalculateFibSharedContextThreadVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCK_ISOLATE_AND_CALCULATE_FIB_SHARED_CONTEXT_THREAD_VTABLE));
        self.context.destroy();
        JoinableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Local<Context>) {
        JoinableThread::construct(self, c"LockIsolateAndCalculateFibThread".p());
        self.m().vptr = Ptr::new(rt::table!(LOCK_ISOLATE_AND_CALCULATE_FIB_SHARED_CONTEXT_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Persistent::with_isolate(isolate, context);
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(lock = Locker::construct(self.isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let context = Local::make_persistent_base(self.isolate, self.context.base.p());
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
        LockIsolateAndCalculateFibSharedContextThread::destroy(&*this)
    }
}

pub static LOCK_ISOLATE_AND_CALCULATE_FIB_SHARED_CONTEXT_THREAD_VTABLE: rt::Const<(
    rt::VTable<LockIsolateAndCalculateFibSharedContextThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LockIsolateAndCalculateFibSharedContextThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockerUnlockerThread {
    pub base: JoinableThread,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(LockerUnlockerThread, base: JoinableThread);

impl LockerUnlockerThread {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        JoinableThread::construct(self, c"LockerUnlockerThread".p());
        self.m().vptr = Ptr::new(rt::table!(LOCKER_UNLOCKER_THREAD_VTABLE));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(&self) {
        self.isolate.discard_thread_specific_metadata(); // No-op
        {
            rt::object!(lock = Locker::construct(self.isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
            let context = Context::make(
                self.isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            {
                rt::object!(context_scope = ContextScope::construct(context));
                calc_fib_and_check(context);
            }
            {
                rt::object!(thread = LockIsolateAndCalculateFibSharedContextThread::construct(self.isolate, context));
                self.isolate.exit();
                rt::object!(unlocker = Unlocker::construct(self.isolate));
                thread.start();
                thread.join();
            }
            self.isolate.enter();
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        self.isolate.discard_thread_specific_metadata();
        self.isolate.discard_thread_specific_metadata(); // No-op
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
        type_info: ptr::null(),
        slots: LockerUnlockerThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Use unlocker inside of a Locker, multiple threads.
pub unsafe fn test_locker_unlocker() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    for _ in 0..n_threads {
        threads.push_back_move(
            ({
                let p = rt::operator_new(size_of::<LockerUnlockerThread>()).cast::<LockerUnlockerThread>();
                p.construct(isolate);
                p
            })
            .cast(),
        );
    }
    start_join_and_delete_threads(threads.p());
    isolate.dispose();
}

pub static REGISTER_TEST_LOCKER_UNLOCKER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_locker_unlocker() {
    REGISTER_TEST_LOCKER_UNLOCKER.p().construct(
        Some(test_locker_unlocker),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LockerUnlocker".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCKER_UNLOCKER.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockTwiceAndUnlockThread {
    pub base: JoinableThread,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(LockTwiceAndUnlockThread, base: JoinableThread);

impl LockTwiceAndUnlockThread {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        JoinableThread::construct(self, c"LockTwiceAndUnlockThread".p());
        self.m().vptr = Ptr::new(rt::table!(LOCK_TWICE_AND_UNLOCK_THREAD_VTABLE));
        self.m().isolate = isolate;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(lock = Locker::construct(self.isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        let context = Context::make(
            self.isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        {
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        {
            rt::object!(second_lock = Locker::construct(self.isolate));
            rt::object!(thread = LockIsolateAndCalculateFibSharedContextThread::construct(self.isolate, context));
            self.isolate.exit();
            rt::object!(unlocker = Unlocker::construct(self.isolate));
            thread.start();
            thread.join();
        }
        self.isolate.enter();
        rt::object!(context_scope = ContextScope::construct(context));
        calc_fib_and_check(context);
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
        type_info: ptr::null(),
        slots: LockTwiceAndUnlockThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Use Unlocker inside two Lockers.
pub unsafe fn test_lock_twice_and_unlock() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    for _ in 0..n_threads {
        threads.push_back_move(
            ({
                let p = rt::operator_new(size_of::<LockTwiceAndUnlockThread>()).cast::<LockTwiceAndUnlockThread>();
                p.construct(isolate);
                p
            })
            .cast(),
        );
    }
    start_join_and_delete_threads(threads.p());
    isolate.dispose();
}

pub static REGISTER_TEST_LOCK_TWICE_AND_UNLOCK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_twice_and_unlock() {
    REGISTER_TEST_LOCK_TWICE_AND_UNLOCK.p().construct(
        Some(test_lock_twice_and_unlock),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LockTwiceAndUnlock".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_TWICE_AND_UNLOCK.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockAndUnlockDifferentIsolatesThread {
    pub base: JoinableThread,
    pub isolate1: Ptr<Isolate>,
    pub isolate2: Ptr<Isolate>,
}

rt::derives!(LockAndUnlockDifferentIsolatesThread, base: JoinableThread);

impl LockAndUnlockDifferentIsolatesThread {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, isolate1: Ptr<Isolate>, isolate2: Ptr<Isolate>) {
        JoinableThread::construct(self, c"LockAndUnlockDifferentIsolatesThread".p());
        self.m().vptr = Ptr::new(rt::table!(LOCK_AND_UNLOCK_DIFFERENT_ISOLATES_THREAD_VTABLE));
        self.m().isolate1 = isolate1;
        self.m().isolate2 = isolate2;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::scoped!(unique_ptr<LockIsolateAndCalculateFibSharedContextThread, default_delete<LockIsolateAndCalculateFibSharedContextThread>>, thread = unique_ptr::<LockIsolateAndCalculateFibSharedContextThread, default_delete<LockIsolateAndCalculateFibSharedContextThread>>::new());
        rt::object!(lock1 = Locker::construct(self.isolate1));
        check!(Locker::is_locked(self.isolate1), c"v8::Locker::IsLocked(isolate1_)");
        check!(!Locker::is_locked(self.isolate2), c"!v8::Locker::IsLocked(isolate2_)");
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate1));
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate1));
            let context1 = Context::make(
                self.isolate1,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            {
                rt::object!(context_scope = ContextScope::construct(context1));
                calc_fib_and_check(context1);
            }
            thread.reset::<(), (), (), ()>({
                let p = rt::operator_new(size_of::<LockIsolateAndCalculateFibSharedContextThread>())
                    .cast::<LockIsolateAndCalculateFibSharedContextThread>();
                p.construct(self.isolate1, context1);
                p
            });
        }
        rt::object!(unlock1 = Unlocker::construct(self.isolate1));
        rt::object!(lock2 = Locker::construct(self.isolate2));
        check!(!Locker::is_locked(self.isolate1), c"!v8::Locker::IsLocked(isolate1_)");
        check!(Locker::is_locked(self.isolate2), c"v8::Locker::IsLocked(isolate2_)");
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate2));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate2));
        let context2 = Context::make(
            self.isolate2,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        {
            rt::object!(context_scope = ContextScope::construct(context2));
            calc_fib_and_check(context2);
        }
        check!(!Locker::is_locked(self.isolate1), c"!v8::Locker::IsLocked(isolate1_)");
        check!(Locker::is_locked(self.isolate2), c"v8::Locker::IsLocked(isolate2_)");
        rt::object!(context_scope = ContextScope::construct(context2));
        thread.start();
        calc_fib_and_check(context2);
        thread.join();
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
        LockAndUnlockDifferentIsolatesThread::destroy(&*this)
    }
}

pub static LOCK_AND_UNLOCK_DIFFERENT_ISOLATES_THREAD_VTABLE: rt::Const<(
    rt::VTable<LockAndUnlockDifferentIsolatesThreadVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LockAndUnlockDifferentIsolatesThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

/// Lock two isolates and unlock one of them.
pub unsafe fn test_lock_and_unlock_different_isolates() {
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate1 = Isolate::make(create_params);
    let isolate2 = Isolate::make(create_params);
    rt::object!(thread = LockAndUnlockDifferentIsolatesThread::construct(isolate1, isolate2));
    thread.start();
    thread.join();
    isolate2.dispose();
    isolate1.dispose();
}

pub static REGISTER_TEST_LOCK_AND_UNLOCK_DIFFERENT_ISOLATES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_and_unlock_different_isolates() {
    REGISTER_TEST_LOCK_AND_UNLOCK_DIFFERENT_ISOLATES.p().construct(
        Some(test_lock_and_unlock_different_isolates),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LockAndUnlockDifferentIsolates".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_AND_UNLOCK_DIFFERENT_ISOLATES.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockUnlockLockThread {
    pub base: JoinableThread,
    pub isolate: Ptr<Isolate>,
    pub context: Persistent<Context>,
}

rt::derives!(LockUnlockLockThread, base: JoinableThread);

impl LockUnlockLockThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCK_UNLOCK_LOCK_THREAD_VTABLE));
        self.context.destroy();
        JoinableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, context: Local<Context>) {
        JoinableThread::construct(self, c"LockUnlockLockThread".p());
        self.m().vptr = Ptr::new(rt::table!(LOCK_UNLOCK_LOCK_THREAD_VTABLE));
        self.m().isolate = isolate;
        self.m().context = Persistent::with_isolate(isolate, context);
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(lock1 = Locker::construct(self.isolate));
        check!(Locker::is_locked(self.isolate), c"v8::Locker::IsLocked(isolate_)");
        check!(!Locker::is_locked(CcTest::isolate()), c"!v8::Locker::IsLocked(CcTest::isolate())");
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
            let context = Local::make_persistent_base(self.isolate, self.context.base.p());
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        rt::object!(unlock1 = Unlocker::construct(self.isolate));
        check!(!Locker::is_locked(self.isolate), c"!v8::Locker::IsLocked(isolate_)");
        check!(!Locker::is_locked(CcTest::isolate()), c"!v8::Locker::IsLocked(CcTest::isolate())");
        rt::object!(lock2 = Locker::construct(self.isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(self.isolate));
        let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
        check!(Locker::is_locked(self.isolate), c"v8::Locker::IsLocked(isolate_)");
        check!(!Locker::is_locked(CcTest::isolate()), c"!v8::Locker::IsLocked(CcTest::isolate())");
        let context = Local::make_persistent_base(self.isolate, self.context.base.p());
        rt::object!(context_scope = ContextScope::construct(context));
        calc_fib_and_check(context);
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
        type_info: ptr::null(),
        slots: LockUnlockLockThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Locker inside an Unlocker inside a Locker.
pub unsafe fn test_lock_unlock_lock_multithreaded() {
    let n_threads: i32 = 100;
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
    let isolate = Isolate::make(create_params);
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    {
        rt::object!(locker_ = Locker::construct(isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Context::make(
            isolate,
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        for _ in 0..n_threads {
            threads.push_back_move(
                ({
                    let p = rt::operator_new(size_of::<LockUnlockLockThread>()).cast::<LockUnlockLockThread>();
                    p.construct(isolate, context);
                    p
                })
                .cast(),
            );
        }
    }
    start_join_and_delete_threads(threads.p());
    isolate.dispose();
}

pub static REGISTER_TEST_LOCK_UNLOCK_LOCK_MULTITHREADED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_unlock_lock_multithreaded() {
    REGISTER_TEST_LOCK_UNLOCK_LOCK_MULTITHREADED.p().construct(
        Some(test_lock_unlock_lock_multithreaded),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LockUnlockLockMultithreaded".p(),
        true,
        true,
        Ptr::null(),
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

rt::derives!(LockUnlockLockDefaultIsolateThread, base: JoinableThread);

impl LockUnlockLockDefaultIsolateThread {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_THREAD_VTABLE));
        self.context.destroy();
        JoinableThread::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, context: Local<Context>) {
        JoinableThread::construct(self, c"LockUnlockLockDefaultIsolateThread".p());
        self.m().vptr = Ptr::new(rt::table!(LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_THREAD_VTABLE));
        self.m().context = Persistent::with_isolate(CcTest::isolate(), context);
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(lock1 = Locker::construct(CcTest::isolate()));
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(CcTest::isolate()));
            let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
            let context = Local::make_persistent_base(CcTest::isolate(), self.context.base.p());
            rt::object!(context_scope = ContextScope::construct(context));
            calc_fib_and_check(context);
        }
        rt::object!(unlock1 = Unlocker::construct(CcTest::isolate()));
        rt::object!(lock2 = Locker::construct(CcTest::isolate()));
        let _isolate_scope = rt::scoped(IsolateScope::new(CcTest::isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
        let context = Local::make_persistent_base(CcTest::isolate(), self.context.base.p());
        rt::object!(context_scope = ContextScope::construct(context));
        calc_fib_and_check(context);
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
    type_info: ptr::null(),
    slots: LockUnlockLockDefaultIsolateThreadVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        run: |p0| unsafe { (*p0).run() },
    },
},));

/// Locker inside an Unlocker inside a Locker for default isolate.
pub unsafe fn test_lock_unlock_lock_default_isolate_multithreaded() {
    let n_threads: i32 = 100;
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    CcTest::isolate().exit();
    {
        rt::object!(locker_ = Locker::construct(CcTest::isolate()));
        let _isolate_scope = rt::scoped(IsolateScope::new(CcTest::isolate()));
        let _handle_scope = rt::scoped(HandleScope::new(CcTest::isolate()));
        let context = Context::make(
            CcTest::isolate(),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        for _ in 0..n_threads {
            threads.push_back_move(
                ({
                    let p = rt::operator_new(size_of::<LockUnlockLockDefaultIsolateThread>())
                        .cast::<LockUnlockLockDefaultIsolateThread>();
                    p.construct(context);
                    p
                })
                .cast(),
            );
        }
    }
    start_join_and_delete_threads(threads.p());
    CcTest::isolate().enter();
}

pub static REGISTER_TEST_LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_MULTITHREADED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_lock_unlock_lock_default_isolate_multithreaded() {
    REGISTER_TEST_LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_MULTITHREADED.p().construct(
        Some(test_lock_unlock_lock_default_isolate_multithreaded),
        c"../../test/cctest/test-lockers.cc".p(),
        c"LockUnlockLockDefaultIsolateMultithreaded".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_LOCK_UNLOCK_LOCK_DEFAULT_ISOLATE_MULTITHREADED.p());
}

pub unsafe fn test_regress1433() {
    for _ in 0..10i32 {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        {
            rt::object!(lock = Locker::construct(isolate));
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            let context = Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
            rt::object!(context_scope = ContextScope::construct(context));
            let source = v8_str(c"1+1".p());
            let script = Ptr::to(&mut Script::compile(context, source, Ptr::null())).to_local_checked();
            let result = Ptr::to(&mut script.run(context)).to_local_checked();
            rt::object!(utf8 = Utf8Value::construct(isolate, result));
        }
        isolate.dispose();
    }
}

pub static REGISTER_TEST_REGRESS1433: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_regress1433() {
    REGISTER_TEST_REGRESS1433.p().construct(
        Some(test_regress1433),
        c"../../test/cctest/test-lockers.cc".p(),
        c"Regress1433".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS1433.p());
}

pub static SIMPLE_EXTENSION_SOURCE: rt::Global<Ptr<i8>> =
    rt::Global::new(Ptr::new(c"(function Foo() {  return 4;})() ".as_ptr()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsolateGenesisThread {
    pub base: JoinableThread,
    pub count: i32,
    pub extension_names: Ptr<Ptr<i8>>,
}

rt::derives!(IsolateGenesisThread, base: JoinableThread);

impl IsolateGenesisThread {
    #[inline]
    pub unsafe fn destroy(&self) { JoinableThread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, count: i32, extension_names: Ptr<Ptr<i8>>) {
        JoinableThread::construct(self, c"IsolateGenesisThread".p());
        self.m().vptr = Ptr::new(rt::table!(ISOLATE_GENESIS_THREAD_VTABLE));
        self.m().count = count;
        self.m().extension_names = extension_names;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(create_params = CreateParams::construct());
        create_params.m().array_buffer_allocator = CcTest::array_buffer_allocator();
        let isolate = Isolate::make(create_params);
        {
            let _isolate_scope = rt::scoped(IsolateScope::new(isolate));
            let mut extensions = ExtensionConfiguration::with_name_count(self.count, self.extension_names);
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            Context::make(
                isolate,
                extensions.p(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null()),
            );
        }
        isolate.dispose();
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
        type_info: ptr::null(),
        slots: IsolateGenesisThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

/// Test installing extensions in separate isolates concurrently.
/// http://code.google.com/p/v8/issues/detail?id=1821
pub unsafe fn test_extensions_registration() {
    let n_threads: i32 = 40;
    let mut extension_names: [Ptr<i8>; 8] = [
        c"test0".p(),
        c"test1".p(),
        c"test2".p(),
        c"test3".p(),
        c"test4".p(),
        c"test5".p(),
        c"test6".p(),
        c"test7".p(),
    ];
    for name in rt::values_in(extension_names.p()) {
        register_extension(make_unique(name, *SIMPLE_EXTENSION_SOURCE.p(), 0, Ptr::null(), -1));
    }
    rt::scoped!(
        vector<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>,
        threads = vector::<Ptr<JoinableThread>, allocator<Ptr<JoinableThread>>>::new()
    );
    threads.reserve(n_threads as usize);
    for _ in 0..n_threads {
        threads.push_back_move(
            ({
                let p = rt::operator_new(size_of::<IsolateGenesisThread>()).cast::<IsolateGenesisThread>();
                p.construct(8, extension_names.p().cast());
                p
            })
            .cast(),
        );
    }
    start_join_and_delete_threads(threads.p());
}

pub static REGISTER_TEST_EXTENSIONS_REGISTRATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_extensions_registration() {
    REGISTER_TEST_EXTENSIONS_REGISTRATION.p().construct(
        Some(test_extensions_registration),
        c"../../test/cctest/test-lockers.cc".p(),
        c"ExtensionsRegistration".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_EXTENSIONS_REGISTRATION.p());
}
