// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrOptimizingCompileDispatcherTestConstructTest,
    UniquePtrOptimizingCompileDispatcherTestNonBlockingFlushTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::atomic_utils::{AtomicValue, AtomicValueCastHelper};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::semaphore::Semaphore;
use crate::src::codegen::compiler::{
    ClearExceptionFlag, CompilationJobState, CompilationJobStatus, Compiler, TurbofanCompilationJob,
};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::common::globals::BlockingBehavior;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileDispatcher, OptimizingCompileTaskExecutor,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::shared_function_info::{IsCompiledScope, SharedFunctionInfo};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_native_context;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithNativeContext};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, assert_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockingCompilationJob {
    pub base: TurbofanCompilationJob,
    pub shared: Handle_2<SharedFunctionInfo>,
    pub zone: Zone,
    pub info: OptimizedCompilationInfo,
    pub blocking: AtomicValue<bool>,
    pub semaphore: Semaphore,
}

rt::derives!(BlockingCompilationJob, base: TurbofanCompilationJob);

impl BlockingCompilationJob {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, function: Handle_2<JSFunction>) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BLOCKING_COMPILATION_JOB_VTABLE));
        TurbofanCompilationJob::construct(self, isolate, self.info.p(), CompilationJobState::ReadyToExecute);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BLOCKING_COMPILATION_JOB_VTABLE));
        self.m().shared = Handle_2::with_object(function.shared(), isolate);
        self.zone.construct(isolate.allocator(), c"BlockingCompilationJob".p());
        self.info.construct_with_zone(self.zone.p(), isolate, self.shared, function, CodeKind::TURBOFAN_JS);
        self.m().blocking = AtomicValue::new::<AtomicValueCastHelper<bool>>(false);
        self.semaphore.construct(0);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BLOCKING_COMPILATION_JOB_VTABLE));
        self.semaphore.destroy();
        self.info.destroy();
        self.zone.destroy();
        TurbofanCompilationJob::destroy(self);
    }

    #[inline]
    pub unsafe fn is_blocking(&self) -> bool { self.blocking.value_2() }

    #[inline]
    pub unsafe fn signal(&self) { self.semaphore.signal(); }

    /// OptimiziedCompilationJob implementation.
    #[inline]
    pub unsafe fn prepare_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus { unreachable!() }

    #[inline]
    pub unsafe fn execute_job_impl(
        &self,
        stats: Ptr<RuntimeCallStats>,
        local_isolate: Ptr<LocalIsolate>,
    ) -> CompilationJobStatus {
        self.blocking.set_value::<AtomicValueCastHelper<bool>>(true);
        self.semaphore.wait();
        self.blocking.set_value::<AtomicValueCastHelper<bool>>(false);
        CompilationJobStatus::SUCCEEDED
    }

    #[inline]
    pub unsafe fn finalize_job_impl(&self, isolate: Ptr<Isolate>) -> CompilationJobStatus {
        CompilationJobStatus::SUCCEEDED
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockingCompilationJobVtable {
    pub destroy: unsafe fn(*mut BlockingCompilationJob),
    pub delete: unsafe fn(*mut BlockingCompilationJob),
    pub prepare_job_impl: unsafe fn(*mut BlockingCompilationJob, *mut Isolate) -> u32,
    pub execute_job_impl: unsafe fn(*mut BlockingCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> u32,
    pub finalize_job_impl: unsafe fn(*mut BlockingCompilationJob, *mut Isolate) -> u32,
    pub finalize_order: unsafe fn(*const BlockingCompilationJob) -> i32,
    pub dispose_on_main_thread: unsafe fn(*mut BlockingCompilationJob),
}

pub static BLOCKING_COMPILATION_JOB_VTABLE: rt::Const<(rt::VTable<BlockingCompilationJobVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BlockingCompilationJobVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            prepare_job_impl: |p0, p1| unsafe { (*p0).prepare_job_impl(Ptr::new(p1)) as u32 },
            execute_job_impl: |p0, p1, p2| unsafe { (*p0).execute_job_impl(Ptr::new(p1), Ptr::new(p2)) as u32 },
            finalize_job_impl: |p0, p1| unsafe { (*p0).finalize_job_impl(Ptr::new(p1)) as u32 },
            finalize_order: |p0| unsafe { Ptr::new(p0 as *mut TurbofanCompilationJob).finalize_order() },
            dispose_on_main_thread: |p0| unsafe {
                Ptr::new(p0 as *mut TurbofanCompilationJob).dispose_on_main_thread()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestConstructTest {
    pub base: TestWithNativeContext,
}

rt::derives!(OptimizingCompileDispatcherTestConstructTest, base: TestWithNativeContext);

impl OptimizingCompileDispatcherTestConstructTest {
    pub unsafe fn test_body(&self) {
        rt::object!(task_executor = OptimizingCompileTaskExecutor::construct());
        rt::object!(
            dispatcher = OptimizingCompileDispatcher::construct(TestWithIsolate::i_isolate(self), task_executor)
        );
        assert_true!(
            OptimizingCompileDispatcher::enabled(),
            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc",
            c"OptimizingCompileDispatcher::Enabled()",
            73
        );
        assert_true_2!(
            dispatcher.is_queue_available(),
            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc",
            c"dispatcher.IsQueueAvailable()",
            74
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OptimizingCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"Construct".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 70)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".p(), 70), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".p(), 70), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOptimizingCompileDispatcherTestConstructTest>(TestFactoryImpl::<OptimizingCompileDispatcherTestConstructTest>::new_optimizing_compile_dispatcher_test_construct_test())).0).release().cast())
    };
}

impl OptimizingCompileDispatcherTestConstructTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OPTIMIZING_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestConstructTestVtable {
    pub destroy: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub delete: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub set_up: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub tear_down: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub test_body: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest),
    pub setup: unsafe fn(*mut OptimizingCompileDispatcherTestConstructTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPTIMIZING_COMPILE_DISPATCHER_TEST_CONSTRUCT_TEST_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileDispatcherTestConstructTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OptimizingCompileDispatcherTestConstructTestVtable {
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
pub struct OptimizingCompileDispatcherTestNonBlockingFlushTest {
    pub base: TestWithNativeContext,
}

rt::derives!(OptimizingCompileDispatcherTestNonBlockingFlushTest, base: TestWithNativeContext);

impl OptimizingCompileDispatcherTestNonBlockingFlushTest {
    pub unsafe fn test_body(&self) {
        let fun = self.run_js_js_function(c"function f() { function g() {}; return g;}; f();".p());
        let mut is_compiled_scope = IsCompiledScope::new();
        assert_true!(
            Compiler::compile(
                TestWithIsolate::i_isolate(self),
                DirectHandle::from_handle(fun),
                ClearExceptionFlag::CLEAR_EXCEPTION,
                is_compiled_scope.p()
            ),
            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc",
            c"Compiler::Compile(i_isolate(), fun, Compiler::CLEAR_EXCEPTION, &is_compiled_scope)",
            82
        );
        rt::object!(task_executor = OptimizingCompileTaskExecutor::construct());
        task_executor.ensure_started();
        rt::object!(
            dispatcher = OptimizingCompileDispatcher::construct(TestWithIsolate::i_isolate(self), task_executor)
        );
        let job = rt::operator_new(size_of::<BlockingCompilationJob>()).cast::<BlockingCompilationJob>();
        job.construct(TestWithIsolate::i_isolate(self), fun);
        let original = TestWithIsolate::i_isolate(self).set_optimizing_compile_dispatcher_for_testing(dispatcher);
        assert_true!(
            OptimizingCompileDispatcher::enabled(),
            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc",
            c"OptimizingCompileDispatcher::Enabled()",
            90
        );
        assert_true!(
            dispatcher.is_queue_available(),
            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc",
            c"dispatcher.IsQueueAvailable()",
            91
        );
        rt::scoped!(unique_ptr<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>, compilation_job = unique_ptr::<TurbofanCompilationJob, default_delete<TurbofanCompilationJob>>::with_ptr(job.cast()));
        assert_true!(
            dispatcher.try_queue_for_optimization(compilation_job.p()),
            c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc",
            c"dispatcher.TryQueueForOptimization(compilation_job)",
            93
        );
        // Busy-wait for the job to run on a background thread.
        while !job.is_blocking() {}
        // Should not block.
        dispatcher.flush(BlockingBehavior::DontBlock);
        // Unblock the job & finish.
        job.signal();
        dispatcher.start_tear_down();
        dispatcher.finish_tear_down();
        task_executor.stop();
        TestWithIsolate::i_isolate(self).set_optimizing_compile_dispatcher_for_testing(original);
    }
}

pub static OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_optimizing_compile_dispatcher_test_non_blocking_flush_test_test_info() {
    *OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"OptimizingCompileDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"NonBlockingFlush".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 77)).0), get_type_id_test_with_native_context(), SuiteApiResolver::<TestWithNativeContext>::get_set_up_case_or_suite(c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".p(), 77), SuiteApiResolver::<TestWithNativeContext>::get_tear_down_case_or_suite(c"../../test/unittests/compiler-dispatcher/optimizing-compile-dispatcher-unittest.cc".p(), 77), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrOptimizingCompileDispatcherTestNonBlockingFlushTest>(TestFactoryImpl::<OptimizingCompileDispatcherTestNonBlockingFlushTest>::new_optimizing_compile_dispatcher_test_non_blocking_flush_test())).0).release().cast())
    };
}

impl OptimizingCompileDispatcherTestNonBlockingFlushTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithNativeContext::construct_test_with_context(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithNativeContext::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizingCompileDispatcherTestNonBlockingFlushTestVtable {
    pub destroy: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub delete: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub set_up: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub tear_down: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub test_body: unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest),
    pub setup:
        unsafe fn(*mut OptimizingCompileDispatcherTestNonBlockingFlushTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OPTIMIZING_COMPILE_DISPATCHER_TEST_NON_BLOCKING_FLUSH_TEST_VTABLE: rt::Const<(
    rt::VTable<OptimizingCompileDispatcherTestNonBlockingFlushTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: OptimizingCompileDispatcherTestNonBlockingFlushTestVtable {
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
