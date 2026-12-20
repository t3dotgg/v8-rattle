// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/gc-invoker-unittest.cc

use crate::include::cppgc::common::{EmbedderStackState, embedder_stack_state};
use crate::include::cppgc::heap::heap_stack_support;
use crate::include::cppgc::platform::Platform;
use crate::include::v8_platform::{PageAllocator, TaskPriority, TaskRunner, TracingController};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4959_ccd31e28fd6c4959, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3,
    make_unique_T_712, unique_ptr_79e7, unique_ptr_95ce, unique_ptr_IdleTask, unique_ptr_JobHandle, unique_ptr_d3c6,
    unique_ptr_fa13,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_ae173, tuple_fe2e};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    A_GCConfig, FieldMatcher_GCConfig_EmbedderStackState, Field_GCConfig_01c3,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    Action, OnceAction, Return, ReturnAction,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::unused__;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    FunctionMocker, MockSpec, UntypedFunctionMockerBase, internal_MockSpec_fn_a2b42,
    internal_TypedExpectation_fn_4ad7a, internal_TypedExpectation_fn_a107c,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Function, WithoutMatchers,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, PolymorphicMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector_vtable {
    pub CollectGarbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub RetryAllocate: unsafe fn(*mut MockGarbageCollector, FunctionRef<unsafe fn(usize) -> bool>) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> __Cr_optional_15d95<i32>,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub UpdateAllocationTimeout: unsafe fn(*mut MockGarbageCollector) -> __Cr_optional_15d95<i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector {
    pub base: GarbageCollector,
    pub gmock01_CollectGarbage_22: FunctionMocker,
    pub gmock01_StartIncrementalGarbageCollection_23: FunctionMocker,
    pub gmock01_RetryAllocate_24: FunctionMocker,
    pub gmock10_epoch_25: FunctionMocker,
    pub gmock10_overridden_stack_state_27: FunctionMocker,
    pub gmock01_set_override_stack_state_28: FunctionMocker,
    pub gmock00_clear_overridden_stack_state_29: FunctionMocker,
    pub gmock00_UpdateAllocationTimeout_31: FunctionMocker,
}

impl rt::Destroy for MockGarbageCollector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockGarbageCollector) { MockGarbageCollector::dtor(this) }
}

pub static MockGarbageCollector_VTABLE: rt::Const<(rt::VTable<MockGarbageCollector_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockGarbageCollector_vtable {
            CollectGarbage: MockGarbageCollector::CollectGarbage,
            StartIncrementalGarbageCollection: MockGarbageCollector::StartIncrementalGarbageCollection,
            RetryAllocate: MockGarbageCollector::RetryAllocate,
            epoch: MockGarbageCollector::epoch,
            overridden_stack_state: MockGarbageCollector::overridden_stack_state,
            set_override_stack_state: MockGarbageCollector::set_override_stack_state,
            clear_overridden_stack_state: MockGarbageCollector::clear_overridden_stack_state,
            UpdateAllocationTimeout: MockGarbageCollector::UpdateAllocationTimeout,
        },
    },));

impl MockGarbageCollector {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut GarbageCollector) = GarbageCollector::new();
        (*this).base.vptr = &raw const MockGarbageCollector_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_224dc(&raw mut (*this).gmock01_CollectGarbage_22);
        FunctionMocker::internal_ctor_224dc(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_23);
        FunctionMocker::internal_ctor_c5235(&raw mut (*this).gmock01_RetryAllocate_24);
        FunctionMocker::internal_ctor_e2052(&raw mut (*this).gmock10_epoch_25);
        FunctionMocker::internal_ctor_f2f00(&raw mut (*this).gmock10_overridden_stack_state_27);
        FunctionMocker::internal_ctor_85b0d(&raw mut (*this).gmock01_set_override_stack_state_28);
        FunctionMocker::internal_ctor_70130(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
        FunctionMocker::internal_ctor_2b5c1(&raw mut (*this).gmock00_UpdateAllocationTimeout_31);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockGarbageCollector_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_dtor_f451f(&raw mut (*this).gmock00_UpdateAllocationTimeout_31);
        FunctionMocker::internal_dtor_d488c(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
        FunctionMocker::internal_dtor_22441(&raw mut (*this).gmock01_set_override_stack_state_28);
        FunctionMocker::internal_dtor_33904(&raw mut (*this).gmock10_overridden_stack_state_27);
        FunctionMocker::internal_dtor_9b99a(&raw mut (*this).gmock10_epoch_25);
        FunctionMocker::internal_dtor_1b13e(&raw mut (*this).gmock01_RetryAllocate_24);
        FunctionMocker::internal_dtor_a3f41(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_23);
        FunctionMocker::internal_dtor_a3f41(&raw mut (*this).gmock01_CollectGarbage_22);
    }

    #[inline]
    pub unsafe fn CollectGarbage(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_CollectGarbage_22.base,
            this as *const rt::c_void,
            c"CollectGarbage".as_ptr(),
        );
        FunctionMocker::Invoke_GCConfig(&raw mut (*this).gmock01_CollectGarbage_22, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_CollectGarbage_WithoutMatchers_ref(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *const Self,
        p1: WithoutMatchers,
        p2: *mut Function,
    ) {
        {
            rt::temp!(t_1, Matcher<GCConfig>);
            A_GCConfig(t_1.p());
            Self::gmock_CollectGarbage(ret, this as *mut Self, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn gmock_CollectGarbage(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        gmock_a0: *const Matcher<GCConfig>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_CollectGarbage_22.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_GCConfig(
            ret,
            &raw mut (*this).gmock01_CollectGarbage_22,
            &mut rt::scoped(<Matcher<GCConfig>>::testing_new_Matcher_GCConfig_ref_d6235(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23.base,
            this as *const rt::c_void,
            c"StartIncrementalGarbageCollection".as_ptr(),
        );
        FunctionMocker::Invoke_GCConfig(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_23, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_StartIncrementalGarbageCollection(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        gmock_a0: *const Matcher<GCConfig>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_GCConfig(
            ret,
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23,
            &mut rt::scoped(<Matcher<GCConfig>>::testing_new_Matcher_GCConfig_ref_d6235(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn RetryAllocate(this: *mut Self, gmock_a0: FunctionRef<unsafe fn(usize) -> bool>) -> bool {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_RetryAllocate_24.base,
            this as *const rt::c_void,
            c"RetryAllocate".as_ptr(),
        );
        FunctionMocker::Invoke_FunctionRef_fn(&raw mut (*this).gmock01_RetryAllocate_24, gmock_a0)
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_epoch_25.base,
            this as *const rt::c_void,
            c"epoch".as_ptr(),
        );
        FunctionMocker::internal_Invoke_97de2(&raw mut (*(this as *mut Self)).gmock10_epoch_25)
    }

    #[inline]
    pub unsafe fn gmock_epoch(this: *const Self) -> MockSpec<__Cr_tuple_ae173> {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*(this as *mut Self)).gmock10_epoch_25.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With(&raw mut (*(this as *mut Self)).gmock10_epoch_25)
    }

    #[inline]
    pub unsafe fn gmock_epoch_WithoutMatchers_ref(
        this: *const Self,
        p1: WithoutMatchers,
        p2: *const Function,
    ) -> MockSpec<__Cr_tuple_ae173> {
        Self::gmock_epoch(this)
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> __Cr_optional_15d95<i32> {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_27.base,
            this as *const rt::c_void,
            c"overridden_stack_state".as_ptr(),
        );
        FunctionMocker::internal_Invoke_7add3(&raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_27)
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, gmock_a0: EmbedderStackState) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_set_override_stack_state_28.base,
            this as *const rt::c_void,
            c"set_override_stack_state".as_ptr(),
        );
        FunctionMocker::Invoke_EmbedderStackState(&raw mut (*this).gmock01_set_override_stack_state_28, gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_clear_overridden_stack_state_29.base,
            this as *const rt::c_void,
            c"clear_overridden_stack_state".as_ptr(),
        );
        FunctionMocker::internal_Invoke_cc88f(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
    }

    #[inline]
    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> __Cr_optional_15d95<i32> {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_UpdateAllocationTimeout_31.base,
            this as *const rt::c_void,
            c"UpdateAllocationTimeout".as_ptr(),
        );
        FunctionMocker::internal_Invoke_916b1(&raw mut (*this).gmock00_UpdateAllocationTimeout_31)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut MockTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockTaskRunner),
    pub delete: unsafe fn(*mut MockTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub gmock02_PostTaskImpl_39: FunctionMocker,
    pub gmock02_PostNonNestableTaskImpl_42: FunctionMocker,
    pub gmock03_PostDelayedTaskImpl_45: FunctionMocker,
    pub gmock03_PostNonNestableDelayedTaskImpl_48: FunctionMocker,
    pub gmock02_PostIdleTaskImpl_51: FunctionMocker,
}

pub static MockTaskRunner_VTABLE: rt::Const<(rt::VTable<MockTaskRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTaskRunner_vtable {
        IdleTasksEnabled: MockTaskRunner::IdleTasksEnabled,
        NonNestableTasksEnabled: MockTaskRunner::NonNestableTasksEnabled,
        NonNestableDelayedTasksEnabled: MockTaskRunner::NonNestableDelayedTasksEnabled,
        destroy: MockTaskRunner::dtor,
        delete: |p0| unsafe {
            MockTaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PostTaskImpl: |p0, p1, p2| unsafe { MockTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2) },
        PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
            MockTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostIdleTaskImpl: |p0, p1, p2| unsafe { MockTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2) },
    },
},));

impl MockTaskRunner {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut TaskRunner) = TaskRunner::new();
        (*this).base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_ctor_c9996(&raw mut (*this).gmock02_PostTaskImpl_39);
        FunctionMocker::internal_ctor_c9996(&raw mut (*this).gmock02_PostNonNestableTaskImpl_42);
        FunctionMocker::internal_ctor_d16fa(&raw mut (*this).gmock03_PostDelayedTaskImpl_45);
        FunctionMocker::internal_ctor_d16fa(&raw mut (*this).gmock03_PostNonNestableDelayedTaskImpl_48);
        FunctionMocker::internal_ctor_e25b4(&raw mut (*this).gmock02_PostIdleTaskImpl_51);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        FunctionMocker::internal_dtor_b8c7b(&raw mut (*this).gmock02_PostIdleTaskImpl_51);
        FunctionMocker::internal_dtor_0b0f0(&raw mut (*this).gmock03_PostNonNestableDelayedTaskImpl_48);
        FunctionMocker::internal_dtor_0b0f0(&raw mut (*this).gmock03_PostDelayedTaskImpl_45);
        FunctionMocker::internal_dtor_21d6e(&raw mut (*this).gmock02_PostNonNestableTaskImpl_42);
        FunctionMocker::internal_dtor_21d6e(&raw mut (*this).gmock02_PostTaskImpl_39);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(
        this: *mut Self,
        mut gmock_a0: __Cr_unique_ptr_Task_abff1,
        gmock_a1: *const SourceLocation,
    ) {
        let _gmock_a0 = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock02_PostTaskImpl_39.base,
            this as *const rt::c_void,
            c"PostTaskImpl".as_ptr(),
        );
        FunctionMocker::Invoke_unique_ptr_Task_SourceLocation_ref(
            &raw mut (*this).gmock02_PostTaskImpl_39,
            __Cr_unique_ptr_Task_abff1::new(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut gmock_a0: __Cr_unique_ptr_Task_abff1,
        gmock_a1: *const SourceLocation,
    ) {
        let _gmock_a0 = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42.base,
            this as *const rt::c_void,
            c"PostNonNestableTaskImpl".as_ptr(),
        );
        FunctionMocker::Invoke_unique_ptr_Task_SourceLocation_ref(
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42,
            __Cr_unique_ptr_Task_abff1::new(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn gmock_PostNonNestableTaskImpl(
        ret: *mut MockSpec<tuple_fe2e>,
        this: *mut Self,
        gmock_a0: *const Matcher<__Cr_unique_ptr_Task_abff1>,
        gmock_a1: *const Matcher<*const SourceLocation, SourceLocation>,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42.base,
            this as *const rt::c_void,
        );
        FunctionMocker::With_Matcher_unique_ptr_Task(
            ret,
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42,
            &mut rt::scoped(<Matcher<__Cr_unique_ptr_Task_abff1>>::testing_new_Matcher_unique_ptr_Task_ref_5db39(
                gmock_a0,
            ))
            .0,
            &mut rt::scoped(
                Matcher::<*const SourceLocation, SourceLocation>::testing_new_Matcher_SourceLocation_ref_ref_6c9ca(
                    gmock_a1,
                ),
            )
            .0,
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut gmock_a0: __Cr_unique_ptr_Task_abff1,
        gmock_a1: f64,
        gmock_a2: *const SourceLocation,
    ) {
        let _gmock_a0 = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock03_PostDelayedTaskImpl_45.base,
            this as *const rt::c_void,
            c"PostDelayedTaskImpl".as_ptr(),
        );
        FunctionMocker::Invoke_unique_ptr_Task_f64_SourceLocation_ref(
            &raw mut (*this).gmock03_PostDelayedTaskImpl_45,
            __Cr_unique_ptr_Task_abff1::new(&raw mut gmock_a0),
            gmock_a1,
            gmock_a2,
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut gmock_a0: __Cr_unique_ptr_Task_abff1,
        gmock_a1: f64,
        gmock_a2: *const SourceLocation,
    ) {
        let _gmock_a0 = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock03_PostNonNestableDelayedTaskImpl_48.base,
            this as *const rt::c_void,
            c"PostNonNestableDelayedTaskImpl".as_ptr(),
        );
        FunctionMocker::Invoke_unique_ptr_Task_f64_SourceLocation_ref(
            &raw mut (*this).gmock03_PostNonNestableDelayedTaskImpl_48,
            __Cr_unique_ptr_Task_abff1::new(&raw mut gmock_a0),
            gmock_a1,
            gmock_a2,
        );
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(
        this: *mut Self,
        mut gmock_a0: unique_ptr_IdleTask,
        gmock_a1: *const SourceLocation,
    ) {
        let _gmock_a0 = rt::guard(&raw mut gmock_a0);
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock02_PostIdleTaskImpl_51.base,
            this as *const rt::c_void,
            c"PostIdleTaskImpl".as_ptr(),
        );
        FunctionMocker::Invoke_unique_ptr_IdleTask(
            &raw mut (*this).gmock02_PostIdleTaskImpl_51,
            unique_ptr_IdleTask::new(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: Platform,
    pub runner_: shared_ptr<TaskRunner>,
    pub tracing_controller_: __Cr_unique_ptr_TracingController_f7ec3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub GetForegroundTaskRunner: unsafe fn(*mut MockPlatform) -> shared_ptr<TaskRunner>,
    pub GetForegroundTaskRunner_2: unsafe fn(*mut MockPlatform, TaskPriority) -> shared_ptr<TaskRunner>,
    pub PostJob: unsafe fn(*mut MockPlatform, TaskPriority, usize) -> unique_ptr_JobHandle,
    pub GetTracingController: unsafe fn(*mut MockPlatform) -> *mut TracingController,
}

impl rt::Destroy for MockPlatform {
    #[inline(always)]
    unsafe fn destroy(this: *mut MockPlatform) { MockPlatform::dtor(this) }
}

pub static MockPlatform_VTABLE: rt::Const<(rt::VTable<MockPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatform_vtable {
        destroy: MockPlatform::dtor,
        delete: |p0| unsafe {
            MockPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: MockPlatform::GetPageAllocator,
        MonotonicallyIncreasingTime: MockPlatform::MonotonicallyIncreasingTime,
        GetForegroundTaskRunner: |p0| unsafe { Platform::GetForegroundTaskRunner(p0 as *mut Platform) },
        GetForegroundTaskRunner_2: MockPlatform::GetForegroundTaskRunner,
        PostJob: |p0, p1, p2| unsafe { Platform::PostJob(p0 as *mut Platform, p1, rt::same_bytes(p2)) },
        GetTracingController: MockPlatform::GetTracingController,
    },
},));

impl MockPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_dtor_d35c7(&raw mut (*this).tracing_controller_);
        <shared_ptr<TaskRunner>>::dtor(&raw mut (*this).runner_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn new(mut runner: shared_ptr<TaskRunner>) -> Self {
        let _runner = rt::guard(&raw mut runner);
        let mut this = Self {
            base: Platform::new(),
            runner_: <shared_ptr<TaskRunner>>::__Cr_new_T_8c1f9(&raw mut runner),
            tracing_controller_: make_unique_T_712::<TracingController>(TracingController::new()),
        };
        this.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator { std::ptr::null_mut::<PageAllocator>() }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 { 0.0 }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(this: *mut Self, priority: TaskPriority) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::__Cr_new_T_d58d3((*this).runner_)
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController { (*this).tracing_controller_.get() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_PrecideGCIsInvokedSynchronously_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_vtable {
    pub destroy: unsafe fn(*mut GCInvokerTest_PrecideGCIsInvokedSynchronously_Test),
    pub delete: unsafe fn(*mut GCInvokerTest_PrecideGCIsInvokedSynchronously_Test),
    pub SetUp: unsafe fn(*mut GCInvokerTest_PrecideGCIsInvokedSynchronously_Test),
    pub TearDown: unsafe fn(*mut GCInvokerTest_PrecideGCIsInvokedSynchronously_Test),
    pub TestBody: unsafe fn(*mut GCInvokerTest_PrecideGCIsInvokedSynchronously_Test),
    pub Setup:
        unsafe fn(*mut GCInvokerTest_PrecideGCIsInvokedSynchronously_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_vtable {
        destroy: GCInvokerTest_PrecideGCIsInvokedSynchronously_Test::dtor,
        delete: |p0| unsafe {
            GCInvokerTest_PrecideGCIsInvokedSynchronously_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInvokerTest_PrecideGCIsInvokedSynchronously_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInvokerTest_PrecideGCIsInvokedSynchronously_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut platform =
            MockPlatform::new(<shared_ptr<TaskRunner>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()));
        let _platform = rt::guard(&raw mut platform);
        rt::local!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        rt::local!(invoker, GCInvoker);
        GCInvoker::ctor(
            invoker,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker = rt::guard(invoker);
        {
            rt::temp!(t_3, PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            internal_MockSpec_fn_a2b42::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8c6a6(
                internal_MockSpec_fn_a2b42::call(
                    {
                        MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher_GCConfig_EmbedderStackState>::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                        Field_GCConfig_01c3(t_3.p(), offset_of!(GCConfig, stack_state) as isize, embedder_stack_state::kNoHeapPointers);
                        t_3.live()
                    });
                            t_2.live()
                        });
                        t_1.live()
                    },
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                89,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kNoHeapPointers))".as_ptr(),
            );
        }
        GCInvoker::CollectGarbage(invoker, GCConfig::PreciseAtomicConfig());
    }
}

pub static GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_test_info_() {
    *GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4959_ccd31e28fd6c4959);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrecideGCIsInvokedSynchronously".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                83,
            ),
            __Cr_unique_ptr_4959_ccd31e28fd6c4959::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCInvokerTest_PrecideGCIsInvokedSynchronously_Test>>(
                    TestFactoryImpl::<GCInvokerTest_PrecideGCIsInvokedSynchronously_Test>::internal_new_26c70(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTest_PrecideGCIsInvokedSynchronously_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_vtable {
    pub destroy: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test),
    pub delete: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test),
    pub SetUp: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test),
    pub TearDown: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test),
    pub TestBody: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test),
    pub Setup: unsafe fn(
        *mut GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_vtable {
        destroy: GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test::dtor,
        delete: |p0| unsafe {
            GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut platform =
            MockPlatform::new(<shared_ptr<TaskRunner>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()));
        let _platform = rt::guard(&raw mut platform);
        rt::local!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        rt::local!(invoker, GCInvoker);
        GCInvoker::ctor(
            invoker,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kSupportsConservativeStackScan,
        );
        let _invoker = rt::guard(invoker);
        {
            rt::temp!(t_3, PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            internal_MockSpec_fn_a2b42::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8c6a6(
                internal_MockSpec_fn_a2b42::call(
                    {
                        MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                            PolymorphicMatcher::<FieldMatcher_GCConfig_EmbedderStackState>::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                        Field_GCConfig_01c3(t_3.p(), offset_of!(GCConfig, stack_state) as isize, embedder_stack_state::kMayContainHeapPointers);
                        t_3.live()
                    });
                            t_2.live()
                        });
                        t_1.live()
                    },
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                100,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            );
        }
        GCInvoker::CollectGarbage(invoker, GCConfig::ConservativeAtomicConfig());
    }
}

pub static GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_test_info_() {
    *GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCIsInvokedSynchronouslyWhenSupported".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_d3c6::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test>,
                >(TestFactoryImpl::<
                    GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test,
                >::internal_new_31dac());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_vtable {
    pub destroy: unsafe fn(*mut GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test),
    pub delete: unsafe fn(*mut GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test),
    pub SetUp: unsafe fn(*mut GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test),
    pub TearDown: unsafe fn(*mut GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test),
    pub TestBody: unsafe fn(*mut GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test),
    pub Setup: unsafe fn(
        *mut GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_vtable {
        destroy: GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test::dtor,
        delete: |p0| unsafe {
            GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<MockTaskRunner>()) as *mut MockTaskRunner;
        *p_1 = rt::zeroed!(MockTaskRunner);
        MockTaskRunner::ctor(p_1);
        let mut runner = <shared_ptr<TaskRunner>>::__Cr_new_MockTaskRunner_0_MockTaskRunner_ptr_300_03eb2(p_1);
        let _runner = rt::guard(&raw mut runner);
        let mut platform = MockPlatform::new(<shared_ptr<TaskRunner>>::__Cr_new_T_d58d3(runner));
        let _platform = rt::guard(&raw mut platform);
        rt::local!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        rt::local!(invoker, GCInvoker);
        GCInvoker::ctor(
            invoker,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker = rt::guard(invoker);
        {
            let mut t_3 = rt::room!(ReturnAction<i32>);
            rt::temp!(t_2, OnceAction<__Cr_function_7c2b3<usize>>);
            internal_TypedExpectation_fn_4ad7a::internal_WillOnce_OnceAction_fn_6b196(
                MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_253be(
                    &mut MockGarbageCollector::gmock_epoch_WithoutMatchers_ref(
                        gc,
                        WithoutMatchers::Get(),
                        std::ptr::null::<Function>(),
                    ),
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    111,
                    c"gc".as_ptr(),
                    c"epoch".as_ptr(),
                ),
                {
                    ReturnAction::<i32>::to_OnceAction_fn_usize_void(t_2.p(), {
                        t_3 = Return::<i32>(0);
                        &raw mut t_3
                    });
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t_5, Matcher<__Cr_unique_ptr_Task_abff1>);
            rt::temp!(t_6, Matcher<*const SourceLocation, SourceLocation>);
            rt::temp!(t_4, MockSpec<tuple_fe2e>);
            MockTaskRunner::gmock_PostNonNestableTaskImpl(
                t_4.p(),
                runner.get() as *mut MockTaskRunner,
                {
                    <Matcher<__Cr_unique_ptr_Task_abff1>>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_f05c0(t_5.p(), unused__.p());
                    t_5.live()
                },
                {
                    Matcher::<*const SourceLocation, SourceLocation>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_25612(t_6.p(), unused__.p());
                    t_6.live()
                },
            );
            MockSpec::<tuple_fe2e>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_df0b1(
                MockSpec::<tuple_fe2e>::call(t_4.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                113,
                c"*static_cast<MockTaskRunner*>(runner.get())".as_ptr(),
                c"PostNonNestableTaskImpl(::testing::_, ::testing::_)".as_ptr(),
            );
        }
        GCInvoker::CollectGarbage(invoker, GCConfig::ConservativeAtomicConfig());
    }
}

pub static GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_test_info_() {
    *GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_79e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCIsScheduledAsPreciseGCViaPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_79e7::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test>,
                >(TestFactoryImpl::<
                    GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test,
                >::internal_new_b15a8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_vtable {
    pub destroy: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test),
    pub delete: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test),
    pub SetUp: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test),
    pub TearDown: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test),
    pub TestBody: unsafe fn(*mut GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test),
    pub Setup: unsafe fn(
        *mut GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_vtable {
        destroy: GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test::dtor,
        delete: |p0| unsafe {
            GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(platform, TestPlatform);
        TestPlatform::ctor(
            platform,
            __Cr_unique_ptr_TracingController_f7ec3::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        let _platform = rt::guard(platform);
        rt::local!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        rt::local!(invoker, GCInvoker);
        GCInvoker::ctor(
            invoker,
            gc as *mut GarbageCollector,
            &raw mut (*platform).base.base,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker = rt::guard(invoker);
        {
            let mut t_2 = rt::room!(ReturnAction<i32>);
            rt::temp!(t_1, Action<__Cr_function_7c2b3<usize>>);
            internal_TypedExpectation_fn_4ad7a::internal_WillRepeatedly_Action_fn_ref_ff0c5(
                MockSpec::<__Cr_tuple_ae173>::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_253be(
                    &mut MockGarbageCollector::gmock_epoch_WithoutMatchers_ref(
                        gc,
                        WithoutMatchers::Get(),
                        std::ptr::null::<Function>(),
                    ),
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    122,
                    c"gc".as_ptr(),
                    c"epoch".as_ptr(),
                ),
                {
                    ReturnAction::<i32>::to_Action_fn_usize_void(t_1.p(), {
                        t_2 = Return::<i32>(0);
                        &raw const t_2
                    });
                    t_1.live()
                },
            );
        }
        {
            rt::temp!(t_3, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage_WithoutMatchers_ref(
                t_3.p(),
                gc,
                WithoutMatchers::Get(),
                std::ptr::null_mut::<Function>(),
            );
            internal_MockSpec_fn_a2b42::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8c6a6(
                t_3.live(),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                123,
                c"gc".as_ptr(),
                c"CollectGarbage".as_ptr(),
            );
        }
        GCInvoker::CollectGarbage(invoker, GCConfig::ConservativeAtomicConfig());
        TestPlatform::RunAllForegroundTasks(platform);
    }
}

pub static GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_test_info_() {
    *GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCIsInvokedAsPreciseGCViaPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_95ce::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test>,
                >(TestFactoryImpl::<
                    GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test,
                >::internal_new_ca8ad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_IncrementalGCIsStarted_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCInvokerTest_IncrementalGCIsStarted_Test_vtable {
    pub destroy: unsafe fn(*mut GCInvokerTest_IncrementalGCIsStarted_Test),
    pub delete: unsafe fn(*mut GCInvokerTest_IncrementalGCIsStarted_Test),
    pub SetUp: unsafe fn(*mut GCInvokerTest_IncrementalGCIsStarted_Test),
    pub TearDown: unsafe fn(*mut GCInvokerTest_IncrementalGCIsStarted_Test),
    pub TestBody: unsafe fn(*mut GCInvokerTest_IncrementalGCIsStarted_Test),
    pub Setup: unsafe fn(*mut GCInvokerTest_IncrementalGCIsStarted_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GCInvokerTest_IncrementalGCIsStarted_Test_VTABLE: rt::Const<(
    rt::VTable<GCInvokerTest_IncrementalGCIsStarted_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GCInvokerTest_IncrementalGCIsStarted_Test_vtable {
        destroy: GCInvokerTest_IncrementalGCIsStarted_Test::dtor,
        delete: |p0| unsafe {
            GCInvokerTest_IncrementalGCIsStarted_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GCInvokerTest_IncrementalGCIsStarted_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GCInvokerTest_IncrementalGCIsStarted_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const GCInvokerTest_IncrementalGCIsStarted_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Since StartIncrementalGarbageCollection doesn't scan the stack, support for
        // conservative stack scanning should not matter.
        let mut platform =
            MockPlatform::new(<shared_ptr<TaskRunner>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()));
        let _platform = rt::guard(&raw mut platform);
        rt::local!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        // Conservative stack scanning supported.
        rt::local!(invoker_with_support, GCInvoker);
        GCInvoker::ctor(
            invoker_with_support,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kSupportsConservativeStackScan,
        );
        let _invoker_with_support = rt::guard(invoker_with_support);
        {
            rt::temp!(t_3, PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState>);
            rt::temp!(t_2, Matcher<GCConfig>);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            internal_MockSpec_fn_a2b42::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8c6a6(internal_MockSpec_fn_a2b42::call({
                MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_1.p(), gc, {
                    PolymorphicMatcher::<FieldMatcher_GCConfig_EmbedderStackState>::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                        Field_GCConfig_01c3(t_3.p(), offset_of!(GCConfig, stack_state) as isize, embedder_stack_state::kMayContainHeapPointers);
                        t_3.live()
                    });
                    t_2.live()
                });
                t_1.live()
            }, WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(), 139, c"gc".as_ptr(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".as_ptr());
        }
        GCInvoker::StartIncrementalGarbageCollection(invoker_with_support, GCConfig::ConservativeIncrementalConfig());
        // Conservative stack scanning *not* supported.
        rt::local!(invoker_without_support, GCInvoker);
        GCInvoker::ctor(
            invoker_without_support,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker_without_support = rt::guard(invoker_without_support);
        {
            rt::temp!(t_7, PolymorphicMatcher<FieldMatcher_GCConfig_EmbedderStackState>);
            rt::temp!(t_6, Matcher<GCConfig>);
            rt::temp!(t_5, internal_MockSpec_fn_a2b42);
            internal_TypedExpectation_fn_a107c::Times(internal_MockSpec_fn_a2b42::internal_InternalExpectedAt_i8_ptr_i32_i8_ptr_i8_ptr_8c6a6(internal_MockSpec_fn_a2b42::call({
                MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_5.p(), gc, {
                    PolymorphicMatcher::<FieldMatcher_GCConfig_EmbedderStackState>::to_Matcher_GCConfig_GCConfig(t_6.p(), {
                        Field_GCConfig_01c3(t_7.p(), offset_of!(GCConfig, stack_state) as isize, embedder_stack_state::kMayContainHeapPointers);
                        t_7.live()
                    });
                    t_6.live()
                });
                t_5.live()
            }, WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(), 147, c"gc".as_ptr(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".as_ptr()), 0);
        }
        GCInvoker::StartIncrementalGarbageCollection(
            invoker_without_support,
            GCConfig::ConservativeIncrementalConfig(),
        );
    }
}

pub static GCInvokerTest_IncrementalGCIsStarted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_IncrementalGCIsStarted_Test_test_info_() {
    *GCInvokerTest_IncrementalGCIsStarted_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fa13);
            <basic_string<i8>>::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"IncrementalGCIsStarted".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    128,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    128,
                ),
                unique_ptr_fa13::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<GCInvokerTest_IncrementalGCIsStarted_Test>>(
                        TestFactoryImpl::<GCInvokerTest_IncrementalGCIsStarted_Test>::internal_new_11063(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl GCInvokerTest_IncrementalGCIsStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
