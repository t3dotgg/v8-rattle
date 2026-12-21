// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/gc-invoker-unittest.cc

use std::ptr;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::StackSupport;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{IdleTask, JobHandle, PageAllocator, Task, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{
    __policy_storage, function, function_2, function_29, function_3, function_30, function_31, function_6,
};
use crate::lib::memory::{
    UniquePtrGCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest,
    UniquePtrGCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest,
    UniquePtrGCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest,
    UniquePtrGCInvokerTestIncrementalGCIsStartedTest, UniquePtrGCInvokerTestPrecideGCIsInvokedSynchronouslyTest,
    allocator, default_delete, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleIdleTask, TupleMatcher, TupleTask, TupleTaskMatcherF64, TupleTaskMatcherSourceLocation, TupleUniquePtr,
    tuple_0,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::tuple::{TupleEmbedderStackState, TupleFnFunctionRef, TupleGCConfig};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    FieldMatcher, field,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, BuiltInDefaultValue, BuiltInDefaultValueBool, BuiltInDefaultValueUsize, OnceAction, ReturnAction, return_,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{N__STATIC, a};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, MockSpec, expect_call_2,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Function, WithoutMatchers,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector {
    pub base: GarbageCollector,
    pub gmock01_collect_garbage_22: FunctionMocker,
    pub gmock01_start_incremental_garbage_collection_23: FunctionMocker,
    pub gmock01_retry_allocate_24: FunctionMocker,
    pub gmock10_epoch_25: FunctionMocker,
    pub gmock10_overridden_stack_state_27: FunctionMocker,
    pub gmock01_set_override_stack_state_28: FunctionMocker,
    pub gmock00_clear_overridden_stack_state_29: FunctionMocker,
    pub gmock00_update_allocation_timeout_31: FunctionMocker,
}

rt::derives!(MockGarbageCollector, base: GarbageCollector);

impl MockGarbageCollector {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<GarbageCollector>().m() = GarbageCollector::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_GARBAGE_COLLECTOR_VTABLE));
        self.gmock01_collect_garbage_22.construct_14();
        self.gmock01_start_incremental_garbage_collection_23.construct_14();
        self.gmock01_retry_allocate_24.construct_2();
        self.gmock10_epoch_25.construct_6();
        self.gmock10_overridden_stack_state_27.construct_4();
        self.gmock01_set_override_stack_state_28.construct_13();
        self.gmock00_clear_overridden_stack_state_29.construct_12();
        self.gmock00_update_allocation_timeout_31.construct_5();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_GARBAGE_COLLECTOR_VTABLE));
        self.gmock00_update_allocation_timeout_31.destroy::<tuple_0, tuple_0, function_3<optional_2<i32>>>();
        self.gmock00_clear_overridden_stack_state_29.destroy::<tuple_0, tuple_0, function_6>();
        self.gmock01_set_override_stack_state_28.destroy::<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState, function<*const __policy_storage, i32>>();
        self.gmock10_overridden_stack_state_27
            .destroy::<tuple_0, tuple_0, function_3<optional_2<EmbedderStackState>>>();
        self.gmock10_epoch_25.destroy::<tuple_0, tuple_0, function_3<usize>>();
        self.gmock01_retry_allocate_24.destroy::<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef, function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>>();
        self.gmock01_start_incremental_garbage_collection_23.destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>();
        self.gmock01_collect_garbage_22.destroy::<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>();
    }

    #[inline]
    pub unsafe fn collect_garbage(&self, gmock_a0: GCConfig) {
        self.gmock01_collect_garbage_22.set_owner_and_name(self.p().cast(), c"CollectGarbage".p());
        self.gmock01_collect_garbage_22.invoke::<_, _, *mut GCConfig>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_collect_garbage(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<GCConfig>>>>,
        gmock_a0: Ptr<Matcher<GCConfig>>,
    ) {
        self.gmock01_collect_garbage_22.register_owner(self.p().cast());
        self.gmock01_collect_garbage_22.with(ret, Ptr::to(&mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn gmock_collect_garbage_without_matchers(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<GCConfig>>>>,
        p1: WithoutMatchers,
        p2: Ptr<Function>,
    ) {
        rt::object!(Matcher<GCConfig>, t = a::<GCConfig, GCConfig>());
        self.gmock_collect_garbage(ret, t);
    }

    #[inline]
    pub unsafe fn start_incremental_garbage_collection(&self, gmock_a0: GCConfig) {
        self.gmock01_start_incremental_garbage_collection_23
            .set_owner_and_name(self.p().cast(), c"StartIncrementalGarbageCollection".p());
        self.gmock01_start_incremental_garbage_collection_23.invoke::<_, _, *mut GCConfig>(gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_start_incremental_garbage_collection(
        &self,
        ret: Ptr<MockSpec<TupleMatcher<Matcher<GCConfig>>>>,
        gmock_a0: Ptr<Matcher<GCConfig>>,
    ) {
        self.gmock01_start_incremental_garbage_collection_23.register_owner(self.p().cast());
        self.gmock01_start_incremental_garbage_collection_23
            .with(ret, Ptr::to(&mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0));
    }

    #[inline]
    pub unsafe fn retry_allocate(&self, gmock_a0: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        self.gmock01_retry_allocate_24.set_owner_and_name(self.p().cast(), c"RetryAllocate".p());
        self.gmock01_retry_allocate_24
            .invoke_3::<_, bool, _, FunctionRef<unsafe fn(usize) -> bool>, BuiltInDefaultValueBool>(gmock_a0)
    }

    #[inline]
    pub unsafe fn epoch(&self) -> usize {
        self.gmock10_epoch_25.set_owner_and_name(self.p().cast(), c"epoch".p());
        self.gmock10_epoch_25.invoke_2::<usize, usize, BuiltInDefaultValueUsize>()
    }

    #[inline]
    pub unsafe fn gmock_epoch(&self) -> MockSpec<tuple_0> {
        self.gmock10_epoch_25.register_owner(self.p().cast());
        self.gmock10_epoch_25.with_2()
    }

    #[inline]
    pub unsafe fn gmock_epoch_with_without_matchers(
        &self,
        p1: WithoutMatchers,
        p2: Ptr<Function>,
    ) -> MockSpec<tuple_0> {
        self.gmock_epoch()
    }

    #[inline]
    pub unsafe fn overridden_stack_state(&self) -> optional_2<EmbedderStackState> {
        self.gmock10_overridden_stack_state_27.set_owner_and_name(self.p().cast(), c"overridden_stack_state".p());
        self.gmock10_overridden_stack_state_27.invoke_2::<optional_2<EmbedderStackState>, optional_2<EmbedderStackState>, BuiltInDefaultValue<optional_2<EmbedderStackState>>>()
    }

    #[inline]
    pub unsafe fn set_override_stack_state(&self, gmock_a0: EmbedderStackState) {
        self.gmock01_set_override_stack_state_28.set_owner_and_name(self.p().cast(), c"set_override_stack_state".p());
        self.gmock01_set_override_stack_state_28.invoke::<_, _, i32>(gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(&self) {
        self.gmock00_clear_overridden_stack_state_29
            .set_owner_and_name(self.p().cast(), c"clear_overridden_stack_state".p());
        self.gmock00_clear_overridden_stack_state_29.invoke_fn();
    }

    #[inline]
    pub unsafe fn update_allocation_timeout(&self) -> optional_2<i32> {
        self.gmock00_update_allocation_timeout_31.set_owner_and_name(self.p().cast(), c"UpdateAllocationTimeout".p());
        self.gmock00_update_allocation_timeout_31
            .invoke_2::<optional_2<i32>, optional_2<i32>, BuiltInDefaultValue<optional_2<i32>>>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut MockGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> optional_2<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut MockGarbageCollector) -> optional_2<i32>,
}

impl rt::Destroy for MockGarbageCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockGarbageCollector) { MockGarbageCollector::destroy(&*this) }
}

pub static MOCK_GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<MockGarbageCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MockGarbageCollectorVtable {
            collect_garbage: |p0, p1| unsafe { (*p0).collect_garbage(p1) },
            start_incremental_garbage_collection: |p0, p1| unsafe { (*p0).start_incremental_garbage_collection(p1) },
            retry_allocate: |p0, p1| unsafe { (*p0).retry_allocate(p1) },
            epoch: |p0| unsafe { (*p0).epoch() },
            overridden_stack_state: |p0| unsafe { (*p0).overridden_stack_state() },
            set_override_stack_state: |p0, p1| unsafe {
                (*p0).set_override_stack_state(EmbedderStackState::from_raw(p1))
            },
            clear_overridden_stack_state: |p0| unsafe { (*p0).clear_overridden_stack_state() },
            update_allocation_timeout: |p0| unsafe { (*p0).update_allocation_timeout() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub gmock02_post_task_impl_39: FunctionMocker,
    pub gmock02_post_non_nestable_task_impl_42: FunctionMocker,
    pub gmock03_post_delayed_task_impl_45: FunctionMocker,
    pub gmock03_post_non_nestable_delayed_task_impl_48: FunctionMocker,
    pub gmock02_post_idle_task_impl_51: FunctionMocker,
}

rt::derives!(MockTaskRunner, base: TaskRunner);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<TaskRunner>().m() = TaskRunner::new();
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        self.gmock02_post_task_impl_39.construct_17();
        self.gmock02_post_non_nestable_task_impl_42.construct_17();
        self.gmock03_post_delayed_task_impl_45.construct_18();
        self.gmock03_post_non_nestable_delayed_task_impl_48.construct_18();
        self.gmock02_post_idle_task_impl_51.construct_16();
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockTaskRunnerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        self.gmock02_post_idle_task_impl_51
            .destroy::<TupleIdleTask, TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>, function_29>();
        self.gmock03_post_non_nestable_delayed_task_impl_48.destroy::<TupleTaskMatcherF64, TupleTask, function_31>();
        self.gmock03_post_delayed_task_impl_45.destroy::<TupleTaskMatcherF64, TupleTask, function_31>();
        self.gmock02_post_non_nestable_task_impl_42.destroy::<TupleTaskMatcherSourceLocation, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>();
        self.gmock02_post_task_impl_39.destroy::<TupleTaskMatcherSourceLocation, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>();
        TaskRunner::destroy(self);
    }

    #[inline]
    pub unsafe fn post_task_impl(
        &self,
        mut gmock_a0: unique_ptr<Task, default_delete<Task>>,
        gmock_a1: Ptr<SourceLocation>,
    ) {
        let _gmock_a = rt::guard(gmock_a0.p());
        self.gmock02_post_task_impl_39.set_owner_and_name(self.p().cast(), c"PostTaskImpl".p());
        self.gmock02_post_task_impl_39.invoke_unique_ptr(unique_ptr::new_move(gmock_a0.p()), gmock_a1);
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut gmock_a0: unique_ptr<Task, default_delete<Task>>,
        gmock_a1: Ptr<SourceLocation>,
    ) {
        let _gmock_a = rt::guard(gmock_a0.p());
        self.gmock02_post_non_nestable_task_impl_42.set_owner_and_name(self.p().cast(), c"PostNonNestableTaskImpl".p());
        self.gmock02_post_non_nestable_task_impl_42.invoke_unique_ptr(unique_ptr::new_move(gmock_a0.p()), gmock_a1);
    }

    #[inline]
    pub unsafe fn gmock_post_non_nestable_task_impl(
        &self,
        ret: Ptr<MockSpec<TupleTaskMatcherSourceLocation>>,
        gmock_a0: Ptr<Matcher<unique_ptr<Task, default_delete<Task>>>>,
        gmock_a1: Ptr<Matcher<Ptr<SourceLocation>, SourceLocation>>,
    ) {
        self.gmock02_post_non_nestable_task_impl_42.register_owner(self.p().cast());
        self.gmock02_post_non_nestable_task_impl_42.with_matcher(
            ret,
            Ptr::to(&mut rt::scoped(<Matcher<unique_ptr<Task, default_delete<Task>>>>::new_copy(gmock_a0)).0),
            Ptr::to(&mut rt::scoped(Matcher::<Ptr<SourceLocation>, SourceLocation>::new_copy(gmock_a1)).0),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut gmock_a0: unique_ptr<Task, default_delete<Task>>,
        gmock_a1: f64,
        gmock_a2: Ptr<SourceLocation>,
    ) {
        let _gmock_a = rt::guard(gmock_a0.p());
        self.gmock03_post_delayed_task_impl_45.set_owner_and_name(self.p().cast(), c"PostDelayedTaskImpl".p());
        self.gmock03_post_delayed_task_impl_45.invoke_fn_source_location(
            unique_ptr::new_move(gmock_a0.p()),
            gmock_a1,
            gmock_a2,
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut gmock_a0: unique_ptr<Task, default_delete<Task>>,
        gmock_a1: f64,
        gmock_a2: Ptr<SourceLocation>,
    ) {
        let _gmock_a = rt::guard(gmock_a0.p());
        self.gmock03_post_non_nestable_delayed_task_impl_48
            .set_owner_and_name(self.p().cast(), c"PostNonNestableDelayedTaskImpl".p());
        self.gmock03_post_non_nestable_delayed_task_impl_48.invoke_fn_source_location(
            unique_ptr::new_move(gmock_a0.p()),
            gmock_a1,
            gmock_a2,
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut gmock_a0: unique_ptr<IdleTask, default_delete<IdleTask>>,
        gmock_a1: Ptr<SourceLocation>,
    ) {
        let _gmock_a = rt::guard(gmock_a0.p());
        self.gmock02_post_idle_task_impl_51.set_owner_and_name(self.p().cast(), c"PostIdleTaskImpl".p());
        self.gmock02_post_idle_task_impl_51.invoke_unique_ptr(unique_ptr::new_move(gmock_a0.p()), gmock_a1);
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunnerVtable {
    pub idle_tasks_enabled: unsafe fn(*mut MockTaskRunner) -> bool,
    pub non_nestable_tasks_enabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub non_nestable_delayed_tasks_enabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockTaskRunner),
    pub delete: unsafe fn(*mut MockTaskRunner),
    pub post_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub post_non_nestable_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub post_delayed_task_impl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub post_non_nestable_delayed_task_impl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub post_idle_task_impl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
}

pub static MOCK_TASK_RUNNER_VTABLE: rt::Const<(rt::VTable<MockTaskRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockTaskRunnerVtable {
        idle_tasks_enabled: |p0| unsafe { (*p0).idle_tasks_enabled() },
        non_nestable_tasks_enabled: |p0| unsafe { (*p0).non_nestable_tasks_enabled() },
        non_nestable_delayed_tasks_enabled: |p0| unsafe { (*p0).non_nestable_delayed_tasks_enabled() },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        post_task_impl: |p0, p1, p2| unsafe { (*p0).post_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            (*p0).post_non_nestable_task_impl(rt::same_bytes(p1), Ptr::new(p2))
        },
        post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            (*p0).post_non_nestable_delayed_task_impl(rt::same_bytes(p1), p2, Ptr::new(p3))
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { (*p0).post_idle_task_impl(rt::same_bytes(p1), Ptr::new(p2)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub runner: shared_ptr<TaskRunner>,
    pub tracing_controller: unique_ptr<TracingController, default_delete<TracingController>>,
}

rt::derives!(MockPlatform, base: Platform);

impl MockPlatform {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        self.tracing_controller.destroy::<(), (), (), ()>();
        self.runner.destroy();
        Platform::destroy(self);
    }

    #[inline]
    pub unsafe fn new(mut runner: shared_ptr<TaskRunner>) -> Self {
        let _runner = rt::guard(runner.p());
        let mut this = Self {
            base: Platform::new(),
            runner: shared_ptr::new_move(runner.p()),
            tracing_controller: make_unique(TracingController::new()),
        };
        this.vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { Ptr::null() }

    #[inline]
    pub unsafe fn monotonically_increasing_time(&self) -> f64 { 0.0 }

    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        shared_ptr::new_copy(self.runner)
    }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.tracing_controller.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformVtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub get_page_allocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub get_foreground_task_runner: unsafe fn(*mut MockPlatform) -> shared_ptr<TaskRunner>,
    pub get_foreground_task_runner_2: unsafe fn(*mut MockPlatform, u8) -> shared_ptr<TaskRunner>,
    pub post_job: unsafe fn(*mut MockPlatform, u8, usize) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
}

impl rt::Destroy for MockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockPlatform) { MockPlatform::destroy(&*this) }
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = (*p0).get_page_allocator();
            p_.raw()
        },
        monotonically_increasing_time: |p0| unsafe { (*p0).monotonically_increasing_time() },
        get_foreground_task_runner: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_foreground_task_runner() },
        get_foreground_task_runner_2: |p0, p1| unsafe { (*p0).get_foreground_task_runner(TaskPriority::from_raw(p1)) },
        post_job: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Platform).post_job(TaskPriority::from_raw(p1), rt::same_bytes(p2))
        },
        get_tracing_controller: |p0| unsafe {
            let p_ = (*p0).get_tracing_controller();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestPrecideGCIsInvokedSynchronouslyTest {
    pub base: Test,
}

rt::derives!(GCInvokerTestPrecideGCIsInvokedSynchronouslyTest, base: Test);

impl GCInvokerTestPrecideGCIsInvokedSynchronouslyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(MockPlatform, platform = MockPlatform::new(shared_ptr::from_ptrrtcvoid(Ptr::null())));
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(gc.cast(), platform.p().cast(), StackSupport::NoConservativeStackScan)
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            ({
                field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::NoHeapPointers);
                t.live().to_matcher::<GCConfig, GCConfig>(t_2.p());
                gc.gmock_collect_garbage(t_3.p(), t_2.live());
                t_3.live()
            })
            .call(WithoutMatchers::get(), Ptr::null())
            .internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(),
                89,
                c"gc".p(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kNoHeapPointers))".p(),
            );
        }
        invoker.collect_garbage(GCConfig::precise_atomic_config());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInvokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrecideGCIsInvokedSynchronously".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 83)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 83), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 83), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInvokerTestPrecideGCIsInvokedSynchronouslyTest>(TestFactoryImpl::<GCInvokerTestPrecideGCIsInvokedSynchronouslyTest>::new_gc_invoker_test_precide_gcis_invoked_synchronously_test())).0).release().cast())
    };
}

impl GCInvokerTestPrecideGCIsInvokedSynchronouslyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_INVOKER_TEST_PRECIDE_GCIS_INVOKED_SYNCHRONOUSLY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestPrecideGCIsInvokedSynchronouslyTestVtable {
    pub destroy: unsafe fn(*mut GCInvokerTestPrecideGCIsInvokedSynchronouslyTest),
    pub delete: unsafe fn(*mut GCInvokerTestPrecideGCIsInvokedSynchronouslyTest),
    pub set_up: unsafe fn(*mut GCInvokerTestPrecideGCIsInvokedSynchronouslyTest),
    pub tear_down: unsafe fn(*mut GCInvokerTestPrecideGCIsInvokedSynchronouslyTest),
    pub test_body: unsafe fn(*mut GCInvokerTestPrecideGCIsInvokedSynchronouslyTest),
    pub setup: unsafe fn(*mut GCInvokerTestPrecideGCIsInvokedSynchronouslyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INVOKER_TEST_PRECIDE_GCIS_INVOKED_SYNCHRONOUSLY_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTestPrecideGCIsInvokedSynchronouslyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerTestPrecideGCIsInvokedSynchronouslyTestVtable {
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
pub struct GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest {
    pub base: Test,
}

rt::derives!(GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest, base: Test);

impl GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(MockPlatform, platform = MockPlatform::new(shared_ptr::from_ptrrtcvoid(Ptr::null())));
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(gc.cast(), platform.p().cast(), StackSupport::SupportsConservativeStackScan)
        );
        expect_call_2!(gc, c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc", 100);
        invoker.collect_garbage(GCConfig::conservative_atomic_config());
    }
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_conservative_gcis_invoked_synchronously_when_supported_test_test_info() {
    *GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInvokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCIsInvokedSynchronouslyWhenSupported".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 93)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 93), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 93), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest>(TestFactoryImpl::<GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest>::new_gc_invoker_test_conservative_gcis_invoked_synchronously_when_supported_test())).0).release().cast())
    };
}

impl GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTestVtable {
    pub destroy: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest),
    pub delete: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest),
    pub set_up: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest),
    pub tear_down: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest),
    pub test_body: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest),
    pub setup: unsafe fn(
        *mut GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTestVtable {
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
pub struct GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest {
    pub base: Test,
}

rt::derives!(GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest, base: Test);

impl GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest {
    pub unsafe fn test_body(&self) {
        let p = rt::operator_new(size_of::<MockTaskRunner>()).cast::<MockTaskRunner>();
        *p.m() = rt::zeroed!(MockTaskRunner);
        p.construct();
        rt::scoped!(shared_ptr<TaskRunner>, runner = <shared_ptr<TaskRunner>>::with_ptr_2(p));
        rt::scoped!(MockPlatform, platform = MockPlatform::new(shared_ptr::new_copy(runner)));
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(gc.cast(), platform.p().cast(), StackSupport::NoConservativeStackScan)
        );
        {
            let mut t = rt::room!(ReturnAction<i32>);
            rt::temp!(t_2, OnceAction<function_3<usize>>);
            Ptr::to(&mut gc.gmock_epoch_with_without_matchers(WithoutMatchers::get(), Ptr::null()))
                .internal_expected_at::<tuple_0, function_3<usize>>(
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(),
                    111,
                    c"gc".p(),
                    c"epoch".p(),
                )
                .will_once({
                    t = return_::<i32>(0);
                    t.to_once_action::<usize, function_3<usize>>(t_2.p());
                    t_2.live()
                });
        }
        {
            rt::temp!(t, Matcher<unique_ptr<Task, default_delete<Task>>>);
            rt::temp!(t_2, Matcher<Ptr<SourceLocation>, SourceLocation>);
            rt::temp!(t_3, MockSpec<TupleTaskMatcherSourceLocation>);
            runner.get().cast::<MockTaskRunner>().gmock_post_non_nestable_task_impl(
                t_3.p(),
                {
                    t.p().construct_from_value_void(N__STATIC.p());
                    t.live()
                },
                {
                    t_2.p().construct_from_value_void(N__STATIC.p());
                    t_2.live()
                },
            );
            t_3.live()
                .call(WithoutMatchers::get(), Ptr::null())
                .internal_expected_at::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, function_30>(
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(),
                    113,
                    c"*static_cast<MockTaskRunner*>(runner.get())".p(),
                    c"PostNonNestableTaskImpl(::testing::_, ::testing::_)".p(),
                );
        }
        invoker.collect_garbage(GCConfig::conservative_atomic_config());
    }
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_conservative_gcis_scheduled_as_precise_gc_via_platform_test_test_info() {
    *GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInvokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCIsScheduledAsPreciseGCViaPlatform".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 104)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 104), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 104), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest>(TestFactoryImpl::<GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest>::new_gc_invoker_test_conservative_gcis_scheduled_as_precise_gc_via_platform_test())).0).release().cast())
    };
}

impl GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTestVtable {
    pub destroy: unsafe fn(*mut GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest),
    pub delete: unsafe fn(*mut GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest),
    pub set_up: unsafe fn(*mut GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest),
    pub tear_down: unsafe fn(*mut GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest),
    pub test_body: unsafe fn(*mut GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest),
    pub setup: unsafe fn(
        *mut GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTestVtable {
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
pub struct GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest {
    pub base: Test,
}

rt::derives!(GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest, base: Test);

impl GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest {
    pub unsafe fn test_body(&self) {
        rt::object!(platform = TestPlatform::construct(unique_ptr::from_ptrrtcvoid(Ptr::null())));
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(gc.cast(), platform.base.base.p(), StackSupport::NoConservativeStackScan)
        );
        {
            rt::temp!(t, Action<function_3<usize>>);
            Ptr::to(&mut gc.gmock_epoch_with_without_matchers(WithoutMatchers::get(), Ptr::null()))
                .internal_expected_at::<tuple_0, function_3<usize>>(
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(),
                    122,
                    c"gc".p(),
                    c"epoch".p(),
                )
                .will_repeatedly({
                    return_::<i32>(0).to_action::<usize, function_3<usize>>(t.p());
                    t.live()
                });
        }
        {
            rt::temp!(t, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            gc.gmock_collect_garbage_without_matchers(t.p(), WithoutMatchers::get(), Ptr::null());
            t.live().internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(),
                123,
                c"gc".p(),
                c"CollectGarbage".p(),
            );
        }
        invoker.collect_garbage(GCConfig::conservative_atomic_config());
        platform.run_all_foreground_tasks();
    }
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_conservative_gcis_invoked_as_precise_gc_via_platform_test_test_info() {
    *GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInvokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConservativeGCIsInvokedAsPreciseGCViaPlatform".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 117)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 117), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 117), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest>(TestFactoryImpl::<GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest>::new_gc_invoker_test_conservative_gcis_invoked_as_precise_gc_via_platform_test())).0).release().cast())
    };
}

impl GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTestVtable {
    pub destroy: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest),
    pub delete: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest),
    pub set_up: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest),
    pub tear_down: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest),
    pub test_body: unsafe fn(*mut GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest),
    pub setup: unsafe fn(
        *mut GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTestVtable {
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
pub struct GCInvokerTestIncrementalGCIsStartedTest {
    pub base: Test,
}

rt::derives!(GCInvokerTestIncrementalGCIsStartedTest, base: Test);

impl GCInvokerTestIncrementalGCIsStartedTest {
    pub unsafe fn test_body(&self) {
        // Since start_incremental_garbage_collection doesn't scan the stack, support for
        // conservative stack scanning should not matter.
        rt::scoped!(MockPlatform, platform = MockPlatform::new(shared_ptr::from_ptrrtcvoid(Ptr::null())));
        rt::object!(gc = MockGarbageCollector::construct());
        // Conservative stack scanning supported.
        rt::object!(
            invoker_with_support =
                GCInvoker::construct(gc.cast(), platform.p().cast(), StackSupport::SupportsConservativeStackScan)
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            ({
                field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::MayContainHeapPointers);
                t.live().to_matcher::<GCConfig, GCConfig>(t_2.p());
                gc.gmock_start_incremental_garbage_collection(t_3.p(), t_2.live());
                t_3.live()
            }).call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 139, c"gc".p(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".p());
        }
        invoker_with_support.start_incremental_garbage_collection(GCConfig::conservative_incremental_config());
        // Conservative stack scanning *not* supported.
        rt::object!(
            invoker_without_support =
                GCInvoker::construct(gc.cast(), platform.p().cast(), StackSupport::NoConservativeStackScan)
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec<TupleMatcher<Matcher<GCConfig>>>);
            ({
                field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::MayContainHeapPointers);
                t.live().to_matcher::<GCConfig, GCConfig>(t_2.p());
                gc.gmock_start_incremental_garbage_collection(t_3.p(), t_2.live());
                t_3.live()
            }).call(WithoutMatchers::get(), Ptr::null()).internal_expected_at::<TupleGCConfig, function<*const __policy_storage, *mut GCConfig>>(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 147, c"gc".p(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".p()).times_i32(0);
        }
        invoker_without_support.start_incremental_garbage_collection(GCConfig::conservative_incremental_config());
    }
}

pub static GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_incremental_gcis_started_test_test_info() {
    *GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GCInvokerTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncrementalGCIsStarted".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 128)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 128), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".p(), 128), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGCInvokerTestIncrementalGCIsStartedTest>(TestFactoryImpl::<GCInvokerTestIncrementalGCIsStartedTest>::new_gc_invoker_test_incremental_gcis_started_test())).0).release().cast())
    };
}

impl GCInvokerTestIncrementalGCIsStartedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestIncrementalGCIsStartedTestVtable {
    pub destroy: unsafe fn(*mut GCInvokerTestIncrementalGCIsStartedTest),
    pub delete: unsafe fn(*mut GCInvokerTestIncrementalGCIsStartedTest),
    pub set_up: unsafe fn(*mut GCInvokerTestIncrementalGCIsStartedTest),
    pub tear_down: unsafe fn(*mut GCInvokerTestIncrementalGCIsStartedTest),
    pub test_body: unsafe fn(*mut GCInvokerTestIncrementalGCIsStartedTest),
    pub setup: unsafe fn(*mut GCInvokerTestIncrementalGCIsStartedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTestIncrementalGCIsStartedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GCInvokerTestIncrementalGCIsStartedTestVtable {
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
