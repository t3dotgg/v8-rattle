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
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::string::string;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_1cb19;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3, unique_ptr_IdleTask, unique_ptr_JobHandle,
};
use crate::src::copies::lib::__optional::optional::optional_EmbedderStackState;
use crate::src::heap::cppgc_internal::garbage_collector::GarbageCollector;
use crate::src::heap::cppgc_internal::gc_invoker::GCInvoker;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_4959_ccd31e28fd6c4959, make_unique_1065, make_unique_232f, make_unique_4eee, make_unique_5efd,
    make_unique_TracingController_0, make_unique_d2f4, unique_ptr_79e7, unique_ptr_95ce, unique_ptr_d3c6,
    unique_ptr_fa13,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    A_GCConfig, Field_GCConfig_01c3,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_FunctionMocker_fn_0e7dd, internal_FunctionMocker_fn_1a817, internal_FunctionMocker_fn_491d5,
    internal_FunctionMocker_fn_539a5, internal_FunctionMocker_fn_68340, internal_FunctionMocker_fn_8cdf7,
    internal_FunctionMocker_fn_b7364, internal_FunctionMocker_fn_be2e8, internal_FunctionMocker_fn_de577,
    internal_FunctionMocker_fn_e71e1, internal_MockSpec_fn_20649, internal_MockSpec_fn_a2b42,
    internal_MockSpec_fn_a8a01, internal_TypedExpectation_fn_4ad7a, internal_TypedExpectation_fn_a107c,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{internal_Function_fn_7a8b2,
internal_Function_fn_e86e0};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher_GCConfig, Matcher_SourceLocation_ref, Matcher_unique_ptr_Task, PolymorphicMatcher_a673,
};
use crate::test_::unittests::heap::cppgc::test_platform::TestPlatform;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_actions::{
    ReturnAction_i32, Return_i32, testing_Action_fn_9d0a5, testing_OnceAction_fn_5842d,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_function_mocker::{
    ThisRefAdjuster_const_i32, ThisRefAdjuster_i32,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::unused__;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::UntypedFunctionMockerBase;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::WithoutMatchers;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_Test, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector_vtable {
    pub CollectGarbage: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub StartIncrementalGarbageCollection: unsafe fn(*mut MockGarbageCollector, GCConfig),
    pub RetryAllocate: unsafe fn(*mut MockGarbageCollector, base_FunctionRef_fn_1cb19) -> bool,
    pub epoch: unsafe fn(*const MockGarbageCollector) -> usize,
    pub overridden_stack_state: unsafe fn(*const MockGarbageCollector) -> optional_EmbedderStackState,
    pub set_override_stack_state: unsafe fn(*mut MockGarbageCollector, EmbedderStackState),
    pub clear_overridden_stack_state: unsafe fn(*mut MockGarbageCollector),
    pub UpdateAllocationTimeout: unsafe fn(*mut MockGarbageCollector) -> optional_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockGarbageCollector {
    pub base: GarbageCollector,
    pub gmock01_CollectGarbage_22: internal_FunctionMocker_fn_b7364,
    pub gmock01_StartIncrementalGarbageCollection_23: internal_FunctionMocker_fn_b7364,
    pub gmock01_RetryAllocate_24: internal_FunctionMocker_fn_68340,
    pub gmock10_epoch_25: internal_FunctionMocker_fn_8cdf7,
    pub gmock10_overridden_stack_state_27: internal_FunctionMocker_fn_491d5,
    pub gmock01_set_override_stack_state_28: internal_FunctionMocker_fn_539a5,
    pub gmock00_clear_overridden_stack_state_29: internal_FunctionMocker_fn_0e7dd,
    pub gmock00_UpdateAllocationTimeout_31: internal_FunctionMocker_fn_be2e8,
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
        internal_FunctionMocker_fn_b7364::ctor(&raw mut (*this).gmock01_CollectGarbage_22);
        internal_FunctionMocker_fn_b7364::ctor(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_23);
        internal_FunctionMocker_fn_68340::ctor(&raw mut (*this).gmock01_RetryAllocate_24);
        internal_FunctionMocker_fn_8cdf7::ctor(&raw mut (*this).gmock10_epoch_25);
        internal_FunctionMocker_fn_491d5::ctor(&raw mut (*this).gmock10_overridden_stack_state_27);
        internal_FunctionMocker_fn_539a5::ctor(&raw mut (*this).gmock01_set_override_stack_state_28);
        internal_FunctionMocker_fn_0e7dd::ctor(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
        internal_FunctionMocker_fn_be2e8::ctor(&raw mut (*this).gmock00_UpdateAllocationTimeout_31);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockGarbageCollector_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_be2e8::dtor(&raw mut (*this).gmock00_UpdateAllocationTimeout_31);
        internal_FunctionMocker_fn_0e7dd::dtor(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
        internal_FunctionMocker_fn_539a5::dtor(&raw mut (*this).gmock01_set_override_stack_state_28);
        internal_FunctionMocker_fn_491d5::dtor(&raw mut (*this).gmock10_overridden_stack_state_27);
        internal_FunctionMocker_fn_8cdf7::dtor(&raw mut (*this).gmock10_epoch_25);
        internal_FunctionMocker_fn_68340::dtor(&raw mut (*this).gmock01_RetryAllocate_24);
        internal_FunctionMocker_fn_b7364::dtor(&raw mut (*this).gmock01_StartIncrementalGarbageCollection_23);
        internal_FunctionMocker_fn_b7364::dtor(&raw mut (*this).gmock01_CollectGarbage_22);
    }

    #[inline]
    pub unsafe fn CollectGarbage(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_CollectGarbage_22.base,
            this as *const rt::c_void,
            c"CollectGarbage".as_ptr(),
        );
        internal_FunctionMocker_fn_b7364::Invoke(&raw mut (*this).gmock01_CollectGarbage_22, gmock_a0);
    }

    #[inline]
    pub unsafe fn gmock_CollectGarbage_WithoutMatchers_ref(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *const Self,
        p1: WithoutMatchers,
        p2: *mut internal_Function_fn_e86e0,
    ) {
        {
            rt::temp!(t_1, Matcher_GCConfig);
            Self::gmock_CollectGarbage(ret, ThisRefAdjuster_i32::Adjust_MockGarbageCollector(this), {
                A_GCConfig(t_1.p());
                t_1.live()
            });
        }
    }

    #[inline]
    pub unsafe fn gmock_CollectGarbage(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        gmock_a0: *const Matcher_GCConfig,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_CollectGarbage_22.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_b7364::With(
            ret,
            &raw mut (*this).gmock01_CollectGarbage_22,
            &mut rt::scoped(Matcher_GCConfig::testing_new_Matcher_GCConfig_ref_d6235(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn StartIncrementalGarbageCollection(this: *mut Self, gmock_a0: GCConfig) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23.base,
            this as *const rt::c_void,
            c"StartIncrementalGarbageCollection".as_ptr(),
        );
        internal_FunctionMocker_fn_b7364::Invoke(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23,
            gmock_a0,
        );
    }

    #[inline]
    pub unsafe fn gmock_StartIncrementalGarbageCollection(
        ret: *mut internal_MockSpec_fn_a2b42,
        this: *mut Self,
        gmock_a0: *const Matcher_GCConfig,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_b7364::With(
            ret,
            &raw mut (*this).gmock01_StartIncrementalGarbageCollection_23,
            &mut rt::scoped(Matcher_GCConfig::testing_new_Matcher_GCConfig_ref_d6235(gmock_a0)).0,
        );
    }

    #[inline]
    pub unsafe fn RetryAllocate(this: *mut Self, gmock_a0: base_FunctionRef_fn_1cb19) -> bool {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_RetryAllocate_24.base,
            this as *const rt::c_void,
            c"RetryAllocate".as_ptr(),
        );
        internal_FunctionMocker_fn_68340::Invoke(&raw mut (*this).gmock01_RetryAllocate_24, gmock_a0)
    }

    #[inline]
    pub unsafe fn epoch(this: *const Self) -> usize {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_epoch_25.base,
            this as *const rt::c_void,
            c"epoch".as_ptr(),
        );
        internal_FunctionMocker_fn_8cdf7::Invoke(&raw mut (*(this as *mut Self)).gmock10_epoch_25)
    }

    #[inline]
    pub unsafe fn gmock_epoch(this: *const Self) -> internal_MockSpec_fn_20649 {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*(this as *mut Self)).gmock10_epoch_25.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_8cdf7::With(&raw mut (*(this as *mut Self)).gmock10_epoch_25)
    }

    #[inline]
    pub unsafe fn gmock_epoch_WithoutMatchers_ref(
        this: *const Self,
        p1: WithoutMatchers,
        p2: *const internal_Function_fn_7a8b2,
    ) -> internal_MockSpec_fn_20649 {
        Self::gmock_epoch(ThisRefAdjuster_const_i32::Adjust_MockGarbageCollector(this))
    }

    #[inline]
    pub unsafe fn overridden_stack_state(this: *const Self) -> optional_EmbedderStackState {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_27.base,
            this as *const rt::c_void,
            c"overridden_stack_state".as_ptr(),
        );
        internal_FunctionMocker_fn_491d5::Invoke(&raw mut (*(this as *mut Self)).gmock10_overridden_stack_state_27)
    }

    #[inline]
    pub unsafe fn set_override_stack_state(this: *mut Self, gmock_a0: EmbedderStackState) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock01_set_override_stack_state_28.base,
            this as *const rt::c_void,
            c"set_override_stack_state".as_ptr(),
        );
        internal_FunctionMocker_fn_539a5::Invoke(&raw mut (*this).gmock01_set_override_stack_state_28, gmock_a0);
    }

    #[inline]
    pub unsafe fn clear_overridden_stack_state(this: *mut Self) {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_clear_overridden_stack_state_29.base,
            this as *const rt::c_void,
            c"clear_overridden_stack_state".as_ptr(),
        );
        internal_FunctionMocker_fn_0e7dd::Invoke(&raw mut (*this).gmock00_clear_overridden_stack_state_29);
    }

    #[inline]
    pub unsafe fn UpdateAllocationTimeout(this: *mut Self) -> optional_i32 {
        UntypedFunctionMockerBase::SetOwnerAndName(
            &raw mut (*this).gmock00_UpdateAllocationTimeout_31.base,
            this as *const rt::c_void,
            c"UpdateAllocationTimeout".as_ptr(),
        );
        internal_FunctionMocker_fn_be2e8::Invoke(&raw mut (*this).gmock00_UpdateAllocationTimeout_31)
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
    pub gmock02_PostTaskImpl_39: internal_FunctionMocker_fn_1a817,
    pub gmock02_PostNonNestableTaskImpl_42: internal_FunctionMocker_fn_1a817,
    pub gmock03_PostDelayedTaskImpl_45: internal_FunctionMocker_fn_e71e1,
    pub gmock03_PostNonNestableDelayedTaskImpl_48: internal_FunctionMocker_fn_e71e1,
    pub gmock02_PostIdleTaskImpl_51: internal_FunctionMocker_fn_de577,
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
        internal_FunctionMocker_fn_1a817::ctor(&raw mut (*this).gmock02_PostTaskImpl_39);
        internal_FunctionMocker_fn_1a817::ctor(&raw mut (*this).gmock02_PostNonNestableTaskImpl_42);
        internal_FunctionMocker_fn_e71e1::ctor(&raw mut (*this).gmock03_PostDelayedTaskImpl_45);
        internal_FunctionMocker_fn_e71e1::ctor(&raw mut (*this).gmock03_PostNonNestableDelayedTaskImpl_48);
        internal_FunctionMocker_fn_de577::ctor(&raw mut (*this).gmock02_PostIdleTaskImpl_51);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        internal_FunctionMocker_fn_de577::dtor(&raw mut (*this).gmock02_PostIdleTaskImpl_51);
        internal_FunctionMocker_fn_e71e1::dtor(&raw mut (*this).gmock03_PostNonNestableDelayedTaskImpl_48);
        internal_FunctionMocker_fn_e71e1::dtor(&raw mut (*this).gmock03_PostDelayedTaskImpl_45);
        internal_FunctionMocker_fn_1a817::dtor(&raw mut (*this).gmock02_PostNonNestableTaskImpl_42);
        internal_FunctionMocker_fn_1a817::dtor(&raw mut (*this).gmock02_PostTaskImpl_39);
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
        internal_FunctionMocker_fn_1a817::Invoke(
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
        internal_FunctionMocker_fn_1a817::Invoke(
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42,
            __Cr_unique_ptr_Task_abff1::new(&raw mut gmock_a0),
            gmock_a1,
        );
    }

    #[inline]
    pub unsafe fn gmock_PostNonNestableTaskImpl(
        ret: *mut internal_MockSpec_fn_a8a01,
        this: *mut Self,
        gmock_a0: *const Matcher_unique_ptr_Task,
        gmock_a1: *const Matcher_SourceLocation_ref,
    ) {
        UntypedFunctionMockerBase::RegisterOwner(
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42.base,
            this as *const rt::c_void,
        );
        internal_FunctionMocker_fn_1a817::With(
            ret,
            &raw mut (*this).gmock02_PostNonNestableTaskImpl_42,
            &mut rt::scoped(Matcher_unique_ptr_Task::testing_new_Matcher_unique_ptr_Task_ref_5db39(gmock_a0)).0,
            &mut rt::scoped(Matcher_SourceLocation_ref::testing_new_Matcher_SourceLocation_ref_ref_6c9ca(gmock_a1)).0,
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
        internal_FunctionMocker_fn_e71e1::Invoke(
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
        internal_FunctionMocker_fn_e71e1::Invoke(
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
        internal_FunctionMocker_fn_de577::Invoke(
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
    pub runner_: shared_ptr_TaskRunner,
    pub tracing_controller_: __Cr_unique_ptr_TracingController_f7ec3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub GetForegroundTaskRunner: unsafe fn(*mut MockPlatform) -> shared_ptr_TaskRunner,
    pub GetForegroundTaskRunner_2: unsafe fn(*mut MockPlatform, TaskPriority) -> shared_ptr_TaskRunner,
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
        __Cr_unique_ptr_TracingController_f7ec3::dtor(&raw mut (*this).tracing_controller_);
        shared_ptr_TaskRunner::dtor(&raw mut (*this).runner_);
        Platform::dtor(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn new(mut runner: shared_ptr_TaskRunner) -> Self {
        let _runner = rt::guard(&raw mut runner);
        let mut this = Self {
            base: Platform::new(),
            runner_: shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_f4865(&raw mut runner),
            tracing_controller_: make_unique_TracingController_0(),
        };
        this.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator { std::ptr::null_mut::<PageAllocator>() }

    #[inline]
    pub unsafe fn MonotonicallyIncreasingTime(this: *mut Self) -> f64 { 0.0 }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(this: *mut Self, priority: TaskPriority) -> shared_ptr_TaskRunner {
        shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_d9fb6((*this).runner_)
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
        let mut platform = MockPlatform::new(shared_ptr_TaskRunner::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        let _platform = rt::guard(&raw mut platform);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let mut invoker = rt::room!(GCInvoker);
        GCInvoker::ctor(
            &raw mut invoker,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker = rt::guard(&raw mut invoker);
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kNoHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                89,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kNoHeapPointers))".as_ptr(),
            )
        };
        GCInvoker::CollectGarbage(&raw mut invoker, GCConfig::PreciseAtomicConfig());
    }
}

pub static GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_test_info_() {
    *GCInvokerTest_PrecideGCIsInvokedSynchronously_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4959_ccd31e28fd6c4959);
        string::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PrecideGCIsInvokedSynchronously".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    83,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                83,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                83,
            ),
            __Cr_unique_ptr_4959_ccd31e28fd6c4959::release({
                *t_4.p() = make_unique_5efd();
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
        let mut platform = MockPlatform::new(shared_ptr_TaskRunner::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        let _platform = rt::guard(&raw mut platform);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let mut invoker = rt::room!(GCInvoker);
        GCInvoker::ctor(
            &raw mut invoker,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kSupportsConservativeStackScan,
        );
        let _invoker = rt::guard(&raw mut invoker);
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                internal_MockSpec_fn_a2b42::call(
                    t_1.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                100,
                c"gc".as_ptr(),
                c"CollectGarbage(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))"
                    .as_ptr(),
            )
        };
        GCInvoker::CollectGarbage(&raw mut invoker, GCConfig::ConservativeAtomicConfig());
    }
}

pub static GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_test_info_() {
    *GCInvokerTest_ConservativeGCIsInvokedSynchronouslyWhenSupported_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3c6);
        string::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCIsInvokedSynchronouslyWhenSupported".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_d3c6::release({
                *t_4.p() = make_unique_1065();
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
        let mut runner = shared_ptr_TaskRunner::new_MockTaskRunner_0(p_1);
        let _runner = rt::guard(&raw mut runner);
        let mut platform = MockPlatform::new(shared_ptr_TaskRunner::__Cr_new_shared_ptr_TaskRunner_ref_d9fb6(runner));
        let _platform = rt::guard(&raw mut platform);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let mut invoker = rt::room!(GCInvoker);
        GCInvoker::ctor(
            &raw mut invoker,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker = rt::guard(&raw mut invoker);
        {
            let mut t_3 = rt::room!(ReturnAction_i32);
            rt::large_temp!(t_2, testing_OnceAction_fn_5842d);
            internal_TypedExpectation_fn_4ad7a::WillOnce(
                internal_MockSpec_fn_20649::InternalExpectedAt(
                    &mut MockGarbageCollector::gmock_epoch_WithoutMatchers_ref(
                        gc,
                        WithoutMatchers::Get(),
                        std::ptr::null::<internal_Function_fn_7a8b2>(),
                    ),
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    111,
                    c"gc".as_ptr(),
                    c"epoch".as_ptr(),
                ),
                {
                    ReturnAction_i32::to_OnceAction_fn_usize_void(t_2.p(), {
                        t_3 = Return_i32(0);
                        &raw mut t_3
                    });
                    t_2.live()
                },
            )
        };
        {
            rt::temp!(t_5, Matcher_unique_ptr_Task);
            rt::temp!(t_6, Matcher_SourceLocation_ref);
            rt::temp!(t_4, internal_MockSpec_fn_a8a01);
            MockTaskRunner::gmock_PostNonNestableTaskImpl(
                t_4.p(),
                runner.get() as *mut MockTaskRunner,
                {
                    Matcher_unique_ptr_Task::ctor_AnythingMatcher_ref_void(t_5.p(), unused__.p());
                    t_5.live()
                },
                {
                    Matcher_SourceLocation_ref::ctor_AnythingMatcher_ref_void(t_6.p(), unused__.p());
                    t_6.live()
                },
            );
            internal_MockSpec_fn_a8a01::InternalExpectedAt(
                internal_MockSpec_fn_a8a01::call(
                    t_4.live(),
                    WithoutMatchers::Get(),
                    std::ptr::null_mut::<rt::c_void>(),
                ),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                113,
                c"*static_cast<MockTaskRunner*>(runner.get())".as_ptr(),
                c"PostNonNestableTaskImpl(::testing::_, ::testing::_)".as_ptr(),
            )
        };
        GCInvoker::CollectGarbage(&raw mut invoker, GCConfig::ConservativeAtomicConfig());
    }
}

pub static GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_test_info_() {
    *GCInvokerTest_ConservativeGCIsScheduledAsPreciseGCViaPlatform_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_79e7);
        string::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCIsScheduledAsPreciseGCViaPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    104,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                104,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                104,
            ),
            unique_ptr_79e7::release({
                *t_4.p() = make_unique_4eee();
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
        let mut platform = rt::room!(TestPlatform);
        TestPlatform::ctor(
            &raw mut platform,
            __Cr_unique_ptr_TracingController_f7ec3::new_e5bb(std::ptr::null_mut::<rt::c_void>()),
        );
        let _platform = rt::guard(&raw mut platform);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        let mut invoker = rt::room!(GCInvoker);
        GCInvoker::ctor(
            &raw mut invoker,
            gc as *mut GarbageCollector,
            &raw mut platform.base.base,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker = rt::guard(&raw mut invoker);
        {
            let mut t_2 = rt::room!(ReturnAction_i32);
            rt::large_temp!(t_1, testing_Action_fn_9d0a5);
            internal_TypedExpectation_fn_4ad7a::WillRepeatedly(
                internal_MockSpec_fn_20649::InternalExpectedAt(
                    &mut MockGarbageCollector::gmock_epoch_WithoutMatchers_ref(
                        gc,
                        WithoutMatchers::Get(),
                        std::ptr::null::<internal_Function_fn_7a8b2>(),
                    ),
                    c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                    122,
                    c"gc".as_ptr(),
                    c"epoch".as_ptr(),
                ),
                {
                    ReturnAction_i32::to_Action_fn_usize_void(t_1.p(), {
                        t_2 = Return_i32(0);
                        &raw const t_2
                    });
                    t_1.live()
                },
            )
        };
        {
            rt::temp!(t_3, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_CollectGarbage_WithoutMatchers_ref(
                t_3.p(),
                gc,
                WithoutMatchers::Get(),
                std::ptr::null_mut::<internal_Function_fn_e86e0>(),
            );
            internal_MockSpec_fn_a2b42::InternalExpectedAt(
                t_3.live(),
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                123,
                c"gc".as_ptr(),
                c"CollectGarbage".as_ptr(),
            )
        };
        GCInvoker::CollectGarbage(&raw mut invoker, GCConfig::ConservativeAtomicConfig());
        TestPlatform::RunAllForegroundTasks(&raw mut platform);
    }
}

pub static GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_test_info_() {
    *GCInvokerTest_ConservativeGCIsInvokedAsPreciseGCViaPlatform_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_95ce);
        string::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConservativeGCIsInvokedAsPreciseGCViaPlatform".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    117,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                117,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                117,
            ),
            unique_ptr_95ce::release({
                *t_4.p() = make_unique_232f();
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
        let mut platform = MockPlatform::new(shared_ptr_TaskRunner::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        let _platform = rt::guard(&raw mut platform);
        rt::large!(gc, MockGarbageCollector);
        MockGarbageCollector::ctor(gc);
        let _gc = rt::guard(gc);
        // Conservative stack scanning supported.
        let mut invoker_with_support = rt::room!(GCInvoker);
        GCInvoker::ctor(
            &raw mut invoker_with_support,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kSupportsConservativeStackScan,
        );
        let _invoker_with_support = rt::guard(&raw mut invoker_with_support);
        {
            rt::temp!(t_3, PolymorphicMatcher_a673);
            rt::temp!(t_2, Matcher_GCConfig);
            rt::temp!(t_1, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_1.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_2.p(), {
                    Field_GCConfig_01c3(t_3.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_3.live()
                });
                t_2.live()
            });
            internal_MockSpec_fn_a2b42::InternalExpectedAt(internal_MockSpec_fn_a2b42::call(t_1.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(), 139, c"gc".as_ptr(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".as_ptr())
        };
        GCInvoker::StartIncrementalGarbageCollection(
            &raw mut invoker_with_support,
            GCConfig::ConservativeIncrementalConfig(),
        );
        // Conservative stack scanning *not* supported.
        let mut invoker_without_support = rt::room!(GCInvoker);
        GCInvoker::ctor(
            &raw mut invoker_without_support,
            gc as *mut GarbageCollector,
            &raw mut platform as *mut Platform,
            heap_stack_support::kNoConservativeStackScan,
        );
        let _invoker_without_support = rt::guard(&raw mut invoker_without_support);
        {
            rt::temp!(t_7, PolymorphicMatcher_a673);
            rt::temp!(t_6, Matcher_GCConfig);
            rt::temp!(t_5, internal_MockSpec_fn_a2b42);
            MockGarbageCollector::gmock_StartIncrementalGarbageCollection(t_5.p(), gc, {
                PolymorphicMatcher_a673::to_Matcher_GCConfig_GCConfig(t_6.p(), {
                    Field_GCConfig_01c3(t_7.p(), 4, embedder_stack_state::kMayContainHeapPointers);
                    t_7.live()
                });
                t_6.live()
            });
            internal_TypedExpectation_fn_a107c::Times(internal_MockSpec_fn_a2b42::InternalExpectedAt(internal_MockSpec_fn_a2b42::call(t_5.live(), WithoutMatchers::Get(), std::ptr::null_mut::<rt::c_void>()), c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(), 147, c"gc".as_ptr(), c"StartIncrementalGarbageCollection(::testing::Field( &GCConfig::stack_state, StackState::kMayContainHeapPointers))".as_ptr()), 0)
        };
        GCInvoker::StartIncrementalGarbageCollection(
            &raw mut invoker_without_support,
            GCConfig::ConservativeIncrementalConfig(),
        );
    }
}

pub static GCInvokerTest_IncrementalGCIsStarted_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GCInvokerTest_IncrementalGCIsStarted_Test_test_info_() {
    *GCInvokerTest_IncrementalGCIsStarted_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fa13);
        string::ctor_0(t_1.p(), c"GCInvokerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncrementalGCIsStarted".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver_Test::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver_Test::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc/gc-invoker-unittest.cc".as_ptr(),
                128,
            ),
            unique_ptr_fa13::release({
                *t_4.p() = make_unique_d2f4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GCInvokerTest_IncrementalGCIsStarted_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
