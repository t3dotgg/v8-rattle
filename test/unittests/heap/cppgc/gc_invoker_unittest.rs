// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/gc-invoker-unittest.cc

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap::StackSupport;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{IdleTask, PageAllocator, Task, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::{__policy_storage, function, function_2, function_77};
use crate::lib::memory::{
    UniquePtrGCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest,
    UniquePtrGCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest,
    UniquePtrGCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest,
    UniquePtrGCInvokerTestIncrementalGCIsStartedTest, UniquePtrGCInvokerTestPrecideGCIsInvokedSynchronouslyTest,
    UniquePtrIdleTask, UniquePtrJobHandle, UniquePtrTask, UniquePtrTracingController, allocator, make_unique,
    shared_ptr,
};
use crate::lib::optional::optional;
use crate::lib::string::basic_string;
use crate::lib::tuple::{TupleSourceLocationTask, tuple, tuple_2, tuple_5};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    FieldMatcher, field,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, OnceAction, ReturnAction, return_,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{__STATIC, a};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, MockSpec, MockSpec_4, TypedExpectation_16, TypedExpectation_8, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Function, WithoutMatchers,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::offset_of;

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

impl MockGarbageCollector {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const MOCK_GARBAGE_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_14(&raw mut (*this).gmock01_collect_garbage_22);
        FunctionMocker::construct_14(&raw mut (*this).gmock01_start_incremental_garbage_collection_23);
        FunctionMocker::construct_2(&raw mut (*this).gmock01_retry_allocate_24);
        FunctionMocker::construct_6(&raw mut (*this).gmock10_epoch_25);
        FunctionMocker::construct_4(&raw mut (*this).gmock10_overridden_stack_state_27);
        FunctionMocker::construct_13(&raw mut (*this).gmock01_set_override_stack_state_28);
        FunctionMocker::construct_12(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
        FunctionMocker::construct_5(&raw mut (*this).gmock00_update_allocation_timeout_31);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_GARBAGE_COLLECTOR_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::destroy_5(&raw mut (*this).gmock00_update_allocation_timeout_31);
        FunctionMocker::destroy_12(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
        FunctionMocker::destroy_13(&raw mut (*this).gmock01_set_override_stack_state_28);
        FunctionMocker::destroy_4(&raw mut (*this).gmock10_overridden_stack_state_27);
        FunctionMocker::destroy_6(&raw mut (*this).gmock10_epoch_25);
        FunctionMocker::destroy_2(&raw mut (*this).gmock01_retry_allocate_24);
        FunctionMocker::destroy_14(&raw mut (*this).gmock01_start_incremental_garbage_collection_23);
        FunctionMocker::destroy_14(&raw mut (*this).gmock01_collect_garbage_22);
    }

    #[inline]
    pub unsafe fn collect_garbage(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_collect_garbage_22.base,
            this as *const rt::c_void,
            c"CollectGarbage".as_ptr(),
        );
        FunctionMocker::invoke::<GCConfig>(&raw mut (*this).gmock01_collect_garbage_22, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_collect_garbage_without_matchers(
        ret: *mut MockSpec_4,
        this: *const Self,
        p1: WithoutMatchers,
        p2: *mut Function,
    ) {
        {
            rt::temp!(t, Matcher<GCConfig>);
            a::<GCConfig, GCConfig>(t.p());
            Self::gmock_collect_garbage(ret, this as *mut Self, t.live());
        }
    }

    #[inline]
    pub unsafe fn gmock_collect_garbage(ret: *mut MockSpec_4, this: *mut Self, gmock_a0: *const Matcher<GCConfig>) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_collect_garbage_22.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<GCConfig>(
            ret,
            &raw mut (*this).gmock01_collect_garbage_22,
            &mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn start_incremental_garbage_collection(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_start_incremental_garbage_collection_23.base,
            this as *const rt::c_void,
            c"StartIncrementalGarbageCollection".as_ptr(),
        );
        FunctionMocker::invoke::<GCConfig>(&raw mut (*this).gmock01_start_incremental_garbage_collection_23, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_start_incremental_garbage_collection(
        ret: *mut MockSpec_4,
        this: *mut Self,
        gmock_a0: *const Matcher<GCConfig>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock01_start_incremental_garbage_collection_23.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with::<GCConfig>(
            ret,
            &raw mut (*this).gmock01_start_incremental_garbage_collection_23,
            &mut rt::scoped(<Matcher<GCConfig>>::new_copy(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn retry_allocate(this: *mut Self, gmock_a0: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_retry_allocate_24.base,
            this as *const rt::c_void,
            c"RetryAllocate".as_ptr(),
        );
        FunctionMocker::invoke_3::<FunctionRef<unsafe fn(usize) -> bool>, bool>(
            &raw mut (*this).gmock01_retry_allocate_24,
            gmock_a0,
        )
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*(this as *mut Self)).gmock10_epoch_25.base,
            this as *const rt::c_void,
            c"epoch".as_ptr(),
        );
        FunctionMocker::invoke_2::<usize>(&raw mut (*(this as *mut Self)).gmock10_epoch_25)
    }

    #[inline]
    pub unsafe fn gmock_epoch(this: *const Self) -> MockSpec<tuple_5> {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*(this as *mut Self)).gmock10_epoch_25.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with_2(&raw mut (*(this as *mut Self)).gmock10_epoch_25)
    }

    #[inline]
    pub unsafe fn gmock_epoch_with_without_matchers(
        this: *const Self,
        p1: WithoutMatchers,
        p2: *const Function,
    ) -> MockSpec<tuple_5> {
        Self::gmock_epoch(this)
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional<EmbedderStackState> {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_27.base,
            this as *const rt::c_void,
            c"overridden_stack_state".as_ptr(),
        );
        FunctionMocker::invoke_2::<optional<EmbedderStackState>>(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_27,
        )
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, gmock_a0: EmbedderStackState) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock01_set_override_stack_state_28.base,
            this as *const rt::c_void,
            c"set_override_stack_state".as_ptr(),
        );
        FunctionMocker::invoke::<EmbedderStackState>(&raw mut (*this).gmock01_set_override_stack_state_28, gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_clear_overridden_stack_state_29.base,
            this as *const rt::c_void,
            c"clear_overridden_stack_state".as_ptr(),
        );
        FunctionMocker::invoke_fn(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
    }

    #[inline]
    pub unsafe fn update_allocation_timeout(this: *mut Self) -> optional<i32> {
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock00_update_allocation_timeout_31.base,
            this as *const rt::c_void,
            c"UpdateAllocationTimeout".as_ptr(),
        );
        FunctionMocker::invoke_2::<optional<i32>>(&raw mut (*this).gmock00_update_allocation_timeout_31)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollectorVtable {
    pub collect_garbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub start_incremental_garbage_collection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub retry_allocate: unsafe fn(*mut MockGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> optional<EmbedderStackState>,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, i32),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub update_allocation_timeout: unsafe fn(*mut MockGarbageCollector) -> optional<i32>,
}

impl rt::Destroy for MockGarbageCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockGarbageCollector) { MockGarbageCollector::destroy(this) }
}

pub static MOCK_GARBAGE_COLLECTOR_VTABLE: rt::Const<(rt::VTable<MockGarbageCollectorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockGarbageCollectorVtable {
            collect_garbage: MockGarbageCollector::collect_garbage,
            start_incremental_garbage_collection: MockGarbageCollector::start_incremental_garbage_collection,
            retry_allocate: MockGarbageCollector::retry_allocate,
            epoch: MockGarbageCollector::epoch,
            overridden_stack_state: MockGarbageCollector::overridden_stack_state,
            set_override_stack_state: |p0, p1| unsafe {
                MockGarbageCollector::set_override_stack_state(p0, EmbedderStackState::embedder_stack_state(p1))
            },
            clear_overridden_stack_state: MockGarbageCollector::clear_overridden_stack_state,
            update_allocation_timeout: MockGarbageCollector::update_allocation_timeout,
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

impl MockTaskRunner {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = &raw const MOCK_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::construct_17(&raw mut (*this).gmock02_post_task_impl_39);
        FunctionMocker::construct_17(&raw mut (*this).gmock02_post_non_nestable_task_impl_42);
        FunctionMocker::construct_18(&raw mut (*this).gmock03_post_delayed_task_impl_45);
        FunctionMocker::construct_18(&raw mut (*this).gmock03_post_non_nestable_delayed_task_impl_48);
        FunctionMocker::construct_16(&raw mut (*this).gmock02_post_idle_task_impl_51);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_TASK_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::destroy_16(&raw mut (*this).gmock02_post_idle_task_impl_51);
        FunctionMocker::destroy_18(&raw mut (*this).gmock03_post_non_nestable_delayed_task_impl_48);
        FunctionMocker::destroy_18(&raw mut (*this).gmock03_post_delayed_task_impl_45);
        FunctionMocker::destroy_17(&raw mut (*this).gmock02_post_non_nestable_task_impl_42);
        FunctionMocker::destroy_17(&raw mut (*this).gmock02_post_task_impl_39);
        TaskRunner::destroy(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn post_task_impl(this: *mut Self, mut gmock_a0: UniquePtrTask, gmock_a1: *const SourceLocation) {
        let _gmock_a = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock02_post_task_impl_39.base,
            this as *const rt::c_void,
            c"PostTaskImpl".as_ptr(),
        );
        FunctionMocker::invoke_unique_ptr::<Task>(
            &raw mut (*this).gmock02_post_task_impl_39,
            UniquePtrTask::new_move(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut gmock_a0: UniquePtrTask,
        gmock_a1: *const SourceLocation,
    ) {
        let _gmock_a = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock02_post_non_nestable_task_impl_42.base,
            this as *const rt::c_void,
            c"PostNonNestableTaskImpl".as_ptr(),
        );
        FunctionMocker::invoke_unique_ptr::<Task>(
            &raw mut (*this).gmock02_post_non_nestable_task_impl_42,
            UniquePtrTask::new_move(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn gmock_post_non_nestable_task_impl(
        ret: *mut MockSpec<TupleSourceLocationTask>,
        this: *mut Self,
        gmock_a0: *const Matcher<UniquePtrTask>,
        gmock_a1: *const Matcher<*const SourceLocation, SourceLocation>,
    ) {
        UntypedFunctionMockerBase::register_owner(
            &raw mut (*this).gmock02_post_non_nestable_task_impl_42.base,
            this as *const rt::c_void,
        );
        FunctionMocker::with_matcher::<UniquePtrTask, *const SourceLocation, SourceLocation>(
            ret,
            &raw mut (*this).gmock02_post_non_nestable_task_impl_42,
            &mut rt::scoped(<Matcher<UniquePtrTask>>::new_copy(gmock_a0)).0,
            &mut rt::scoped(Matcher::<*const SourceLocation, SourceLocation>::new_copy(gmock_a1)).0,
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut gmock_a0: UniquePtrTask,
        gmock_a1: f64,
        gmock_a2: *const SourceLocation,
    ) {
        let _gmock_a = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock03_post_delayed_task_impl_45.base,
            this as *const rt::c_void,
            c"PostDelayedTaskImpl".as_ptr(),
        );
        FunctionMocker::invoke_fn_source_location(
            &raw mut (*this).gmock03_post_delayed_task_impl_45,
            UniquePtrTask::new_move(&raw mut gmock_a0),
            gmock_a1,
            gmock_a2,
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut gmock_a0: UniquePtrTask,
        gmock_a1: f64,
        gmock_a2: *const SourceLocation,
    ) {
        let _gmock_a = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock03_post_non_nestable_delayed_task_impl_48.base,
            this as *const rt::c_void,
            c"PostNonNestableDelayedTaskImpl".as_ptr(),
        );
        FunctionMocker::invoke_fn_source_location(
            &raw mut (*this).gmock03_post_non_nestable_delayed_task_impl_48,
            UniquePtrTask::new_move(&raw mut gmock_a0),
            gmock_a1,
            gmock_a2,
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut gmock_a0: UniquePtrIdleTask,
        gmock_a1: *const SourceLocation,
    ) {
        let _gmock_a = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::set_owner_and_name(
            &raw mut (*this).gmock02_post_idle_task_impl_51.base,
            this as *const rt::c_void,
            c"PostIdleTaskImpl".as_ptr(),
        );
        FunctionMocker::invoke_unique_ptr::<IdleTask>(
            &raw mut (*this).gmock02_post_idle_task_impl_51,
            UniquePtrIdleTask::new_move(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }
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
    type_info: std::ptr::null(),
    slots: MockTaskRunnerVtable {
        idle_tasks_enabled: MockTaskRunner::idle_tasks_enabled,
        non_nestable_tasks_enabled: MockTaskRunner::non_nestable_tasks_enabled,
        non_nestable_delayed_tasks_enabled: MockTaskRunner::non_nestable_delayed_tasks_enabled,
        destroy: MockTaskRunner::destroy,
        delete: |p0| unsafe {
            MockTaskRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        post_task_impl: |p0, p1, p2| unsafe { MockTaskRunner::post_task_impl(p0, rt::same_bytes(p1), p2) },
        post_non_nestable_task_impl: |p0, p1, p2| unsafe {
            MockTaskRunner::post_non_nestable_task_impl(p0, rt::same_bytes(p1), p2)
        },
        post_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::post_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
        },
        post_non_nestable_delayed_task_impl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::post_non_nestable_delayed_task_impl(p0, rt::same_bytes(p1), p2, p3)
        },
        post_idle_task_impl: |p0, p1, p2| unsafe { MockTaskRunner::post_idle_task_impl(p0, rt::same_bytes(p1), p2) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub runner: shared_ptr<TaskRunner>,
    pub tracing_controller: UniquePtrTracingController,
}

impl MockPlatform {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        UniquePtrTracingController::destroy::<(), (), ()>(&raw mut (*this).tracing_controller);
        <shared_ptr<TaskRunner>>::destroy(&raw mut (*this).runner);
        Platform::destroy(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn new(mut runner: shared_ptr<TaskRunner>) -> Self {
        let _runner = rt::guard(&raw mut runner);
        let mut this = Self {
            base: Platform::new(),
            runner: <shared_ptr<TaskRunner>>::new_move(&raw mut runner),
            tracing_controller: make_unique::<TracingController>(TracingController::new()),
        };
        this.base.vptr = &raw const MOCK_PLATFORM_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn get_page_allocator(this: *mut Self) -> *mut PageAllocator { std::ptr::null_mut::<PageAllocator>() }

    #[inline]
    pub unsafe fn monotonically_increasing_time(this: *mut Self) -> f64 { 0.0 }

    #[inline]
    pub unsafe fn get_foreground_task_runner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::new_copy((*this).runner)
    }

    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController { (*this).tracing_controller.get() }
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
    pub post_job: unsafe fn(*mut MockPlatform, u8, usize) -> UniquePtrJobHandle,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
}

impl rt::Destroy for MockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockPlatform) { MockPlatform::destroy(this) }
}

pub static MOCK_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockPlatformVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatformVtable {
        destroy: MockPlatform::destroy,
        delete: |p0| unsafe {
            MockPlatform::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        get_page_allocator: MockPlatform::get_page_allocator,
        monotonically_increasing_time: MockPlatform::monotonically_increasing_time,
        get_foreground_task_runner: |p0| unsafe { Platform::get_foreground_task_runner(p0 as *mut Platform) },
        get_foreground_task_runner_2: |p0, p1| unsafe {
            MockPlatform::get_foreground_task_runner(p0, TaskPriority::task_priority(p1))
        },
        post_job: |p0, p1, p2| unsafe {
            Platform::post_job(p0 as *mut Platform, TaskPriority::task_priority(p1), rt::same_bytes(p2))
        },
        get_tracing_controller: MockPlatform::get_tracing_controller,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestPrecideGCIsInvokedSynchronouslyTest {
    pub base: Test,
}

impl GCInvokerTestPrecideGCIsInvokedSynchronouslyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            MockPlatform,
            platform = MockPlatform::new(<shared_ptr<TaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()))
        );
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(
                gc as *mut GarbageCollector,
                &raw mut platform as *mut Platform,
                StackSupport::NoConservativeStackScan
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(
                    {
                        MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                field(
                                    t.p(),
                                    offset_of!(GCConfig, stack_state) as isize,
                                    EmbedderStackState::NoHeapPointers,
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    },
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                89,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kNoHeapPointers))".as_ptr(),
            );
        }
        GCInvoker::collect_garbage(invoker, GCConfig::precise_atomic_config());
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInvokerTestPrecideGCIsInvokedSynchronouslyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrecideGCIsInvokedSynchronously".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                83,
            ),
            UniquePtrGCInvokerTestPrecideGCIsInvokedSynchronouslyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInvokerTestPrecideGCIsInvokedSynchronouslyTest>>(TestFactoryImplVtable::<GCInvokerTestPrecideGCIsInvokedSynchronouslyTest>::new_gc_invoker_test_precide_gcis_invoked_synchronously_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTestPrecideGCIsInvokedSynchronouslyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GC_INVOKER_TEST_PRECIDE_GCIS_INVOKED_SYNCHRONOUSLY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GCInvokerTestPrecideGCIsInvokedSynchronouslyTestVtable {
        destroy: GCInvokerTestPrecideGCIsInvokedSynchronouslyTest::destroy,
        delete: |p0| unsafe {
            GCInvokerTestPrecideGCIsInvokedSynchronouslyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInvokerTestPrecideGCIsInvokedSynchronouslyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest {
    pub base: Test,
}

impl GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            MockPlatform,
            platform = MockPlatform::new(<shared_ptr<TaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()))
        );
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(
                gc as *mut GarbageCollector,
                &raw mut platform as *mut Platform,
                StackSupport::SupportsConservativeStackScan
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                MockSpec_4::call(
                    {
                        MockGarbageCollector::gmock_collect_garbage(t_3.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                                field(
                                    t.p(),
                                    offset_of!(GCConfig, stack_state) as isize,
                                    EmbedderStackState::MayContainHeapPointers,
                                );
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    },
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                100,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            );
        }
        GCInvoker::collect_garbage(invoker, GCConfig::conservative_atomic_config());
    }
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_conservative_gcis_invoked_synchronously_when_supported_test_test_info() {
    *GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCIsInvokedSynchronouslyWhenSupported".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                93,
            ),
            UniquePtrGCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest>>(TestFactoryImplVtable::<GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest>::new_gc_invoker_test_conservative_gcis_invoked_synchronously_when_supported_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_SYNCHRONOUSLY_WHEN_SUPPORTED_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTestVtable {
        destroy: GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest::destroy,
        delete: |p0| unsafe {
            GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInvokerTestConservativeGCIsInvokedSynchronouslyWhenSupportedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest {
    pub base: Test,
}

impl GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p = rt::operator_new(size_of::<MockTaskRunner>()) as *mut MockTaskRunner;
        *p = rt::zeroed!(MockTaskRunner);
        MockTaskRunner::construct(p);
        rt::scoped!(shared_ptr<TaskRunner>, runner = <shared_ptr<TaskRunner>>::with_p_3::<MockTaskRunner>(p));
        rt::scoped!(MockPlatform, platform = MockPlatform::new(<shared_ptr<TaskRunner>>::new_copy(runner)));
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(
                gc as *mut GarbageCollector,
                &raw mut platform as *mut Platform,
                StackSupport::NoConservativeStackScan
            )
        );
        {
            let mut t = rt::room!(ReturnAction<i32>);
            rt::temp!(t_2, OnceAction<function_2<usize>>);
            TypedExpectation_8::will_once_2(
                MockSpec::<tuple_5>::internal_expected_at::<tuple_5, function_2<usize>>(
                    &mut MockGarbageCollector::gmock_epoch_with_without_matchers(
                        gc,
                        WithoutMatchers::get(),
                        std::ptr::null::<Function>(),
                    ),
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    111,
                    c"gc".as_ptr(),
                    c"epoch".as_ptr(),
                ),
                {
                    ReturnAction::<i32>::to_fn_once_action_usize(t_2.p(), {
                        t = return_::<i32>(0);
                        &raw mut t
                    });
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, Matcher<UniquePtrTask>);
            rt::temp!(t_2, Matcher<*const SourceLocation, SourceLocation>);
            rt::temp!(t_3, MockSpec<TupleSourceLocationTask>);
            MockTaskRunner::gmock_post_non_nestable_task_impl(
                t_3.p(),
                runner.get() as *mut MockTaskRunner,
                {
                    <Matcher<UniquePtrTask>>::construct_from_m(t.p(), __STATIC.p());
                    t.live()
                },
                {
                    Matcher::<*const SourceLocation, SourceLocation>::construct_from_m(t_2.p(), __STATIC.p());
                    t_2.live()
                },
            );
            MockSpec::<TupleSourceLocationTask>::internal_expected_at::<
                tuple_2<UniquePtrTask, *const SourceLocation>,
                function_77,
            >(
                MockSpec::<TupleSourceLocationTask>::call(
                    t_3.live(),
                    WithoutMatchers::get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                113,
                c"*static_cast<MockTaskRunner*>(runner.get())".as_ptr(),
                c"PostNonNestableTaskImpl(::testing::_, ::testing::_)".as_ptr(),
            );
        }
        GCInvoker::collect_garbage(invoker, GCConfig::conservative_atomic_config());
    }
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_conservative_gcis_scheduled_as_precise_gc_via_platform_test_test_info() {
    *GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCIsScheduledAsPreciseGCViaPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                104,
            ),
            UniquePtrGCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest>>(TestFactoryImplVtable::<GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest>::new_gc_invoker_test_conservative_gcis_scheduled_as_precise_gc_via_platform_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GC_INVOKER_TEST_CONSERVATIVE_GCIS_SCHEDULED_AS_PRECISE_GC_VIA_PLATFORM_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTestVtable {
        destroy: GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest::destroy,
        delete: |p0| unsafe {
            GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInvokerTestConservativeGCIsScheduledAsPreciseGCViaPlatformTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest {
    pub base: Test,
}

impl GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            platform = TestPlatform::construct(UniquePtrTracingController::from_mutrtcvoid(std::ptr::null_mut::<
                rt::c_void,
            >()))
        );
        rt::object!(gc = MockGarbageCollector::construct());
        rt::object!(
            invoker = GCInvoker::construct(
                gc as *mut GarbageCollector,
                &raw mut (*platform).base.base,
                StackSupport::NoConservativeStackScan
            )
        );
        {
            let mut t = rt::room!(ReturnAction<i32>);
            rt::temp!(t_2, Action<function_2<usize>>);
            TypedExpectation_8::will_repeatedly(
                MockSpec::<tuple_5>::internal_expected_at::<tuple_5, function_2<usize>>(
                    &mut MockGarbageCollector::gmock_epoch_with_without_matchers(
                        gc,
                        WithoutMatchers::get(),
                        std::ptr::null::<Function>(),
                    ),
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    122,
                    c"gc".as_ptr(),
                    c"epoch".as_ptr(),
                ),
                {
                    ReturnAction::<i32>::to_fn_action_usize(t_2.p(), {
                        t = return_::<i32>(0);
                        &raw const t
                    });
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, MockSpec_4);
            MockGarbageCollector::gmock_collect_garbage_without_matchers(
                t.p(),
                gc,
                WithoutMatchers::get(),
                std::ptr::null_mut::<Function>(),
            );
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(
                t.live(),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                123,
                c"gc".as_ptr(),
                c"CollectGarbage".as_ptr(),
            );
        }
        GCInvoker::collect_garbage(invoker, GCConfig::conservative_atomic_config());
        TestPlatform::run_all_foreground_tasks(platform);
    }
}

pub static GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_conservative_gcis_invoked_as_precise_gc_via_platform_test_test_info() {
    *GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConservativeGCIsInvokedAsPreciseGCViaPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                117,
            ),
            UniquePtrGCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest>>(TestFactoryImplVtable::<GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest>::new_gc_invoker_test_conservative_gcis_invoked_as_precise_gc_via_platform_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GC_INVOKER_TEST_CONSERVATIVE_GCIS_INVOKED_AS_PRECISE_GC_VIA_PLATFORM_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTestVtable {
        destroy: GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest::destroy,
        delete: |p0| unsafe {
            GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInvokerTestConservativeGCIsInvokedAsPreciseGCViaPlatformTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTestIncrementalGCIsStartedTest {
    pub base: Test,
}

impl GCInvokerTestIncrementalGCIsStartedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Since start_incremental_garbage_collection doesn't scan the stack, support for
        // conservative stack scanning should not matter.
        rt::scoped!(
            MockPlatform,
            platform = MockPlatform::new(<shared_ptr<TaskRunner>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()))
        );
        rt::object!(gc = MockGarbageCollector::construct());
        // Conservative stack scanning supported.
        rt::object!(
            invoker_with_support = GCInvoker::construct(
                gc as *mut GarbageCollector,
                &raw mut platform as *mut Platform,
                StackSupport::SupportsConservativeStackScan
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(MockSpec_4::call({
                MockGarbageCollector::gmock_start_incremental_garbage_collection(t_3.p(), gc, {
                    PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                        field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::MayContainHeapPointers);
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            }, WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(), 139, c"gc".as_ptr(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".as_ptr());
        }
        GCInvoker::start_incremental_garbage_collection(
            invoker_with_support,
            GCConfig::conservative_incremental_config(),
        );
        // Conservative stack scanning *not* supported.
        rt::object!(
            invoker_without_support = GCInvoker::construct(
                gc as *mut GarbageCollector,
                &raw mut platform as *mut Platform,
                StackSupport::NoConservativeStackScan
            )
        );
        {
            rt::temp!(t, PolymorphicMatcher<FieldMatcher>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_3, MockSpec_4);
            TypedExpectation_16::times_i32(MockSpec_4::internal_expected_at::<tuple<GCConfig>, function<*const __policy_storage, *mut GCConfig>>(MockSpec_4::call({
                MockGarbageCollector::gmock_start_incremental_garbage_collection(t_3.p(), gc, {
                    PolymorphicMatcher::<FieldMatcher>::to_gc_config_matcher(t_2.p(), {
                        field(t.p(), offset_of!(GCConfig, stack_state) as isize, EmbedderStackState::MayContainHeapPointers);
                        t.live()
                    });
                    t_2.live()
                });
                t_3.live()
            }, WithoutMatchers::get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(), 147, c"gc".as_ptr(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".as_ptr()), 0);
        }
        GCInvoker::start_incremental_garbage_collection(
            invoker_without_support,
            GCConfig::conservative_incremental_config(),
        );
    }
}

pub static GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_gc_invoker_test_incremental_gcis_started_test_test_info() {
    *GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGCInvokerTestIncrementalGCIsStartedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncrementalGCIsStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrGCInvokerTestIncrementalGCIsStartedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GCInvokerTestIncrementalGCIsStartedTest>>(TestFactoryImplVtable::<GCInvokerTestIncrementalGCIsStartedTest>::new_gc_invoker_test_incremental_gcis_started_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTestIncrementalGCIsStartedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GC_INVOKER_TEST_INCREMENTAL_GCIS_STARTED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: GCInvokerTestIncrementalGCIsStartedTestVtable {
        destroy: GCInvokerTestIncrementalGCIsStartedTest::destroy,
        delete: |p0| unsafe {
            GCInvokerTestIncrementalGCIsStartedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GCInvokerTestIncrementalGCIsStartedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
