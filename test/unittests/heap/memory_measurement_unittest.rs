// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-measurement-unittest.cc

use crate::include::libplatform::libplatform::{idle_task_support, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer, backing_store_initialization_mode};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_ArrayBuffer, Local_Context, Local_String_, MaybeLocal_String_};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, TaskPriority, TaskRunner, Task_vtable,
    ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{
    String_, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegate_Result_, measure_memory_execution};
use crate::lib::__algorithm::sort::sort___wrap_iter_f64_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::shared_ptr::shared_ptr_TaskRunner;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{PtrComprCageBase, allocation_type};
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_MeasureMemoryDelegate_1f441, __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3,
    unique_ptr_IdleTask, unique_ptr_JobHandle, unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
};
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::src::handles::handles::{
    DirectHandle_HeapObject, DirectHandle_JSGlobalObject, DirectHandle_ScopeInfo, DirectHandle_String_, Handle_Context,
    Handle_Map, Handle_NativeContext,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_field::TaggedField_Object_20;
use crate::src::utils::allocation::DeleteArray_u16;
use crate::test_::shared::copies::lib::__memory::unique_ptr::op_eq_Task_default_delete_Task;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_MockTaskRunner_0_684_eb3eb, __Cr_shared_ptr_MockTaskRunner_2bf43,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_045b_712_8045b, __Cr_make_unique_c9ba_712_9c9ba, __Cr_make_unique_dc09_712_8dc09,
    __Cr_make_unique_f70a_712_cf70a, __Cr_unique_ptr_1d6c_71d6c, make_unique_2f54, make_unique_4ef8, make_unique_8f2f,
    make_unique_MockMeasureMemoryDelegate_0, make_unique_aa79, make_unique_bb63, make_unique_c904, unique_ptr_0405,
    unique_ptr_6a11, unique_ptr_8bfe, unique_ptr_977c, unique_ptr_abee, unique_ptr_bb1e, unique_ptr_e1da,
    unique_ptr_ea75, unique_ptr_f9bc,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1ce28, __Cr_source_location___impl_value_f5b4f,
};
use crate::test_::unittests::copies::src::handles::handles::indirect_handle_Context;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_f64_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_1301, GetTypeId_TestWithHeapInternalsAndContext, SuiteApiResolver_2e3c,
    SuiteApiResolver_TestWithHeapInternalsAndContext,
};
use crate::test_::unittests::test_utils::{
    AsciiToTwoByteString, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixin_091f,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateMixin_f343, WithIsolateScopeMixin_0583,
    WithIsolateScopeMixin_daf8,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResource {
    pub base: String__ExternalStringResource,
    pub data_: *mut u16,
    pub length_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResource_vtable {
    pub destroy: unsafe fn(*mut TestResource),
    pub delete: unsafe fn(*mut TestResource),
    pub IsCacheable: unsafe fn(*const TestResource) -> bool,
    pub Unaccount: unsafe fn(*mut TestResource, *mut Isolate),
    pub EstimateMemoryUsage: unsafe fn(*const TestResource) -> usize,
    pub EstimateSharedMemoryUsage:
        unsafe fn(*const TestResource, *mut String__ExternalStringResourceBase_SharedMemoryUsageRecorder),
    pub Dispose: unsafe fn(*mut TestResource),
    pub Lock: unsafe fn(*const TestResource),
    pub Unlock: unsafe fn(*const TestResource),
    pub data: unsafe fn(*const TestResource) -> *const u16,
    pub length: unsafe fn(*const TestResource) -> usize,
}

pub static TestResource_VTABLE: rt::Const<(rt::VTable<TestResource_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestResource_vtable {
        destroy: TestResource::dtor,
        delete: |p0| unsafe {
            TestResource::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        IsCacheable: |p0| unsafe {
            String__ExternalStringResourceBase::IsCacheable(p0 as *const String__ExternalStringResourceBase)
        },
        Unaccount: |p0, p1| unsafe {
            String__ExternalStringResourceBase::Unaccount(p0 as *mut String__ExternalStringResourceBase, p1)
        },
        EstimateMemoryUsage: |p0| unsafe {
            String__ExternalStringResourceBase::EstimateMemoryUsage(p0 as *const String__ExternalStringResourceBase)
        },
        EstimateSharedMemoryUsage: |p0, p1| unsafe {
            String__ExternalStringResourceBase::EstimateSharedMemoryUsage(
                p0 as *const String__ExternalStringResourceBase,
                p1,
            )
        },
        Dispose: |p0| unsafe {
            String__ExternalStringResourceBase::Dispose(p0 as *mut String__ExternalStringResourceBase)
        },
        Lock: |p0| unsafe { String__ExternalStringResourceBase::Lock(p0 as *const String__ExternalStringResourceBase) },
        Unlock: |p0| unsafe {
            String__ExternalStringResourceBase::Unlock(p0 as *const String__ExternalStringResourceBase)
        },
        data: TestResource::data,
        length: TestResource::length,
    },
},));

impl TestResource {
    #[inline]
    pub unsafe fn new(data: *mut u16) -> Self {
        let mut this = Self { base: String__ExternalStringResource::new(), data_: data, length_: 0 };
        this.base.base.vptr = &raw const TestResource_VTABLE.0.0.slots as *const rt::Table;
        while *data.add(this.length_) != 0 {
            this.length_ = this.length_.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const TestResource_VTABLE.0.0.slots as *const rt::Table;
        DeleteArray_u16((*this).data_);
        String__ExternalStringResource::dtor(this as *mut String__ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockMeasureMemoryDelegate {
    pub base: MeasureMemoryDelegate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockMeasureMemoryDelegate_vtable {
    pub destroy: unsafe fn(*mut MockMeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MockMeasureMemoryDelegate),
    pub ShouldMeasure: unsafe fn(*mut MockMeasureMemoryDelegate, usize) -> bool,
    pub MeasurementComplete: unsafe fn(*mut MockMeasureMemoryDelegate, MeasureMemoryDelegate_Result_),
}

pub static MockMeasureMemoryDelegate_VTABLE: rt::Const<(rt::VTable<MockMeasureMemoryDelegate_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockMeasureMemoryDelegate_vtable {
            destroy: MockMeasureMemoryDelegate::dtor,
            delete: |p0| unsafe {
                MockMeasureMemoryDelegate::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            ShouldMeasure: |p0, p1| unsafe { MockMeasureMemoryDelegate::ShouldMeasure(p0, rt::same_bytes(p1)) },
            MeasurementComplete: MockMeasureMemoryDelegate::MeasurementComplete,
        },
    },));

impl MockMeasureMemoryDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MeasureMemoryDelegate::new() };
        this.base.vptr = &raw const MockMeasureMemoryDelegate_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MeasureMemoryDelegate::dtor(this as *mut MeasureMemoryDelegate); }

    #[inline]
    pub unsafe fn ShouldMeasure(this: *mut Self, context: Local_Context) -> bool { true }

    #[inline]
    pub unsafe fn MeasurementComplete(this: *mut Self, result: MeasureMemoryDelegate_Result_) {}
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
    pub delay_: f64,
    pub task_: __Cr_unique_ptr_Task_abff1,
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
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: TaskRunner::new(),
            delay_: -1.0,
            task_: __Cr_unique_ptr_Task_abff1::new_default_delete_Task_0(),
        };
        this.base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Task_abff1::dtor(&raw mut (*this).task_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_Task_abff1::op_assign(&raw mut (*this).task_, &raw mut task);
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1ce28.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        (*this).delay_ = delay_in_seconds;
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f5b4f.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Self::PostDelayedTaskImpl(this, __Cr_unique_ptr_Task_abff1::new(&raw mut task), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn PendingTask(this: *const Self) -> bool {
        !op_eq_Task_default_delete_Task((*this).task_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn Delay(this: *const Self) -> f64 { (*this).delay_ }

    #[inline]
    pub unsafe fn PerformTask(this: *mut Self) {
        let mut task = __Cr_unique_ptr_Task_abff1::new(&raw mut (*this).task_);
        let _task = rt::guard(&raw mut task);
        let this_1 = task.op_arrow();
        ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: DefaultPlatform,
    pub default_platform_: *mut Platform,
    pub task_runner_: __Cr_shared_ptr_MockTaskRunner_2bf43,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MockPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MockPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MockPlatform) -> i32,
    pub GetForegroundTaskRunner: unsafe fn(*mut MockPlatform, *mut Isolate, TaskPriority) -> shared_ptr_TaskRunner,
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MockPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MockPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MockPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MockPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MockPlatform, TaskPriority, usize, f64, *const SourceLocation),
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
        GetPageAllocator: |p0| unsafe { DefaultPlatform::GetPageAllocator(p0 as *mut DefaultPlatform) },
        GetThreadIsolatedAllocator: |p0| unsafe {
            DefaultPlatform::GetThreadIsolatedAllocator(p0 as *mut DefaultPlatform)
        },
        GetZeroSegmentSize: |p0| unsafe { DefaultPlatform::GetZeroSegmentSize(p0 as *mut DefaultPlatform) },
        OnCriticalMemoryPressure: |p0| unsafe { Platform::OnCriticalMemoryPressure(p0 as *mut Platform) },
        NumberOfWorkerThreads: |p0| unsafe { DefaultPlatform::NumberOfWorkerThreads(p0 as *mut DefaultPlatform) },
        GetForegroundTaskRunner: MockPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: |p0, p1| unsafe { DefaultPlatform::IdleTasksEnabled(p0 as *mut DefaultPlatform, p1) },
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: |p0| unsafe {
            DefaultPlatform::MonotonicallyIncreasingTime(p0 as *mut DefaultPlatform)
        },
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: |p0| unsafe { DefaultPlatform::CurrentClockTimeMillis(p0 as *mut DefaultPlatform) },
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: |p0| unsafe { DefaultPlatform::GetStackTracePrinter(p0 as *mut DefaultPlatform) },
        GetTracingController: |p0| unsafe { DefaultPlatform::GetTracingController(p0 as *mut DefaultPlatform) },
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::CreateJobImpl(p0 as *mut DefaultPlatform, p1, rt::same_bytes(p2), p3)
        },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::PostTaskOnWorkerThreadImpl(p0 as *mut DefaultPlatform, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            DefaultPlatform::PostDelayedTaskOnWorkerThreadImpl(
                p0 as *mut DefaultPlatform,
                p1,
                rt::same_bytes(p2),
                p3,
                p4,
            )
        },
    },
},));

impl MockPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, default_platform: *mut Platform) {
        DefaultPlatform::ctor(
            this as *mut DefaultPlatform,
            0,
            idle_task_support::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_a289(),
            priority_mode::kDontApply,
        );
        (*this).base.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).default_platform_ = default_platform;
        (*this).task_runner_ = __Cr_make_shared_MockTaskRunner_0_684_eb3eb();
        rt::check!(!(*this).default_platform_.is_null(), V8_Fatal, c"(default_platform_) != nullptr");
        DefaultPlatform::EnsureBackgroundTaskRunnerInitialized(this as *mut DefaultPlatform);
        V8::SetPlatformForTesting(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        if V8::GetCurrentPlatform() == this as *mut Platform {
            V8::SetPlatformForTesting((*this).default_platform_);
        }
        __Cr_shared_ptr_MockTaskRunner_2bf43::dtor(&raw mut (*this).task_runner_);
        DefaultPlatform::dtor(this as *mut DefaultPlatform);
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        p1: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr_TaskRunner {
        shared_ptr_TaskRunner::__Cr_new_MockTaskRunner_0_shared_ptr_MockTaskRunner_ref_407_8d800((*this).task_runner_)
    }

    #[inline]
    pub unsafe fn PendingTask(this: *const Self) -> bool {
        MockTaskRunner::PendingTask((*this).task_runner_.op_arrow())
    }

    #[inline]
    pub unsafe fn PerformTask(this: *mut Self) { MockTaskRunner::PerformTask((*this).task_runner_.op_arrow()); }

    #[inline]
    pub unsafe fn Delay(this: *const Self) -> f64 { MockTaskRunner::Delay((*this).task_runner_.op_arrow()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin_TestWithPlatform {
    pub base: TestWithPlatform,
    pub mock_platform_: MockPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithMockPlatformMixin_TestWithPlatform),
    pub delete: unsafe fn(*mut WithMockPlatformMixin_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithMockPlatformMixin_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithMockPlatformMixin_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithMockPlatformMixin_TestWithPlatform),
    pub Setup: unsafe fn(*mut WithMockPlatformMixin_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithMockPlatformMixin_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithMockPlatformMixin_TestWithPlatform_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithMockPlatformMixin_TestWithPlatform_vtable {
        destroy: WithMockPlatformMixin_TestWithPlatform::dtor,
        delete: |p0| unsafe {
            WithMockPlatformMixin_TestWithPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithMockPlatformMixin_TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const WithMockPlatformMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        MockPlatform::dtor(&raw mut (*this).mock_platform_);
        TestWithPlatform::dtor(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WithMockPlatformMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        MockPlatform::ctor(
            &raw mut (*this).mock_platform_,
            TestWithPlatform::platform(this as *const TestWithPlatform),
        );
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MockPlatform { &raw mut (*this).mock_platform_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_vtable {
        destroy: MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let global = DirectHandle_JSGlobalObject::new(
            NativeContext::global_object(
                WithInternalIsolateMixin_091f::native_context(this as *const WithInternalIsolateMixin_091f)
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            ),
            WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583),
        );
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NativeContextInferrer::Infer(
                    &raw mut inferrer,
                    PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin_0583::i_isolate(
                        this as *const WithIsolateScopeMixin_0583,
                    )),
                    HeapObject::map(&raw const (*global.op_arrow().op_arrow().op_arrow()).base.base.base.base.base),
                    global.op_deref().base,
                    &raw mut inferred_context,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        160,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inferrer.Infer(i_isolate(), global->map(), *global, &inferred_context)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"native_context()->ptr()".as_ptr(),
                c"inferred_context".as_ptr(),
                &HeapObject::ptr(
                    &raw const (*WithInternalIsolateMixin_091f::native_context(
                        this as *const WithInternalIsolateMixin_091f,
                    )
                    .op_arrow()
                    .op_arrow()
                    .op_arrow())
                    .base
                    .base,
                ),
                &raw const inferred_context,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_test_info_() {
    *MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb1e);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextInferrerGlobalObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    154,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                154,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                154,
            ),
            unique_ptr_bb1e::release({
                *t_4.p() = make_unique_4ef8();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerJSFunction_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSFunction_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSFunction_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSFunction_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSFunction_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSFunction_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_NativeContextInferrerJSFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_vtable {
        destroy: MemoryMeasurementTest_NativeContextInferrerJSFunction_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_NativeContextInferrerJSFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_NativeContextInferrerJSFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_NativeContextInferrerJSFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = DirectHandle_HeapObject::new_HeapObject(WithInternalIsolateMixin_091f::RunJS_HeapObject(
            this as *mut WithInternalIsolateMixin_091f,
            c"(function () { return 1; })".as_ptr(),
        ));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NativeContextInferrer::Infer(
                    &raw mut inferrer,
                    PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin_0583::i_isolate(
                        this as *const WithIsolateScopeMixin_0583,
                    )),
                    HeapObject::map(function.op_arrow().op_arrow().op_arrow()),
                    function.op_deref(),
                    &raw mut inferred_context,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        170,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inferrer.Infer(i_isolate(), function->map(), *function, &inferred_context)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"native_context()->ptr()".as_ptr(),
                c"inferred_context".as_ptr(),
                &HeapObject::ptr(
                    &raw const (*WithInternalIsolateMixin_091f::native_context(
                        this as *const WithInternalIsolateMixin_091f,
                    )
                    .op_arrow()
                    .op_arrow()
                    .op_arrow())
                    .base
                    .base,
                ),
                &raw const inferred_context,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_test_info_() {
    *MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a11);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextInferrerJSFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_6a11::release({
                *t_4.p() = __Cr_make_unique_dc09_712_8dc09();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_NativeContextInferrerJSFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerJSObject_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerJSObject_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSObject_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSObject_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSObject_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSObject_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_NativeContextInferrerJSObject_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_NativeContextInferrerJSObject_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_NativeContextInferrerJSObject_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_NativeContextInferrerJSObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_NativeContextInferrerJSObject_Test_vtable {
        destroy: MemoryMeasurementTest_NativeContextInferrerJSObject_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_NativeContextInferrerJSObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_NativeContextInferrerJSObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_NativeContextInferrerJSObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextInferrerJSObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = DirectHandle_HeapObject::new_HeapObject(WithInternalIsolateMixin_091f::RunJS_HeapObject(
            this as *mut WithInternalIsolateMixin_091f,
            c"({a : 10})".as_ptr(),
        ));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NativeContextInferrer::Infer(
                    &raw mut inferrer,
                    PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin_0583::i_isolate(
                        this as *const WithIsolateScopeMixin_0583,
                    )),
                    HeapObject::map(object.op_arrow().op_arrow().op_arrow()),
                    object.op_deref(),
                    &raw mut inferred_context,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        179,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inferrer.Infer(i_isolate(), object->map(), *object, &inferred_context)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"native_context()->ptr()".as_ptr(),
                c"inferred_context".as_ptr(),
                &HeapObject::ptr(
                    &raw const (*WithInternalIsolateMixin_091f::native_context(
                        this as *const WithInternalIsolateMixin_091f,
                    )
                    .op_arrow()
                    .op_arrow()
                    .op_arrow())
                    .base
                    .base,
                ),
                &raw const inferred_context,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MemoryMeasurementTest_NativeContextInferrerJSObject_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_NativeContextInferrerJSObject_Test_test_info_() {
    *MemoryMeasurementTest_NativeContextInferrerJSObject_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bfe);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextInferrerJSObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_8bfe::release({
                *t_4.p() = __Cr_make_unique_045b_712_8045b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_NativeContextInferrerJSObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsMerge_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsMerge_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsMerge_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsMerge_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsMerge_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsMerge_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsMerge_Test),
    pub Setup:
        unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_NativeContextStatsMerge_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_NativeContextStatsMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_NativeContextStatsMerge_Test_vtable {
        destroy: MemoryMeasurementTest_NativeContextStatsMerge_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_NativeContextStatsMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_NativeContextStatsMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_NativeContextStatsMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextStatsMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = DirectHandle_HeapObject::new_HeapObject(WithInternalIsolateMixin_091f::RunJS_HeapObject(
            this as *mut WithInternalIsolateMixin_091f,
            c"({a : 10})".as_ptr(),
        ));
        let mut stats1 = NativeContextStats::new();
        let _stats1 = rt::guard(&raw mut stats1);
        let mut stats2 = NativeContextStats::new();
        let _stats2 = rt::guard(&raw mut stats2);
        NativeContextStats::IncrementSize(
            &raw mut stats1,
            HeapObject::ptr(
                &raw const (*WithInternalIsolateMixin_091f::native_context(
                    this as *const WithInternalIsolateMixin_091f,
                )
                .op_arrow()
                .op_arrow()
                .op_arrow())
                .base
                .base,
            ),
            HeapObject::map(object.op_arrow().op_arrow().op_arrow()),
            object.op_deref(),
            10,
        );
        NativeContextStats::IncrementSize(
            &raw mut stats2,
            HeapObject::ptr(
                &raw const (*WithInternalIsolateMixin_091f::native_context(
                    this as *const WithInternalIsolateMixin_091f,
                )
                .op_arrow()
                .op_arrow()
                .op_arrow())
                .base
                .base,
            ),
            HeapObject::map(object.op_arrow().op_arrow().op_arrow()),
            object.op_deref(),
            20,
        );
        NativeContextStats::Merge(&raw mut stats1, &raw const stats2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"30u".as_ptr(),
                c"stats1.Get(native_context()->ptr())".as_ptr(),
                &30,
                &NativeContextStats::Get(
                    &raw const stats1,
                    HeapObject::ptr(
                        &raw const (*WithInternalIsolateMixin_091f::native_context(
                            this as *const WithInternalIsolateMixin_091f,
                        )
                        .op_arrow()
                        .op_arrow()
                        .op_arrow())
                        .base
                        .base,
                    ),
                ),
            );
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
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MemoryMeasurementTest_NativeContextStatsMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_NativeContextStatsMerge_Test_test_info_() {
    *MemoryMeasurementTest_NativeContextStatsMerge_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9bc);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextStatsMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_f9bc::release({
                *t_4.p() = __Cr_make_unique_f70a_712_cf70a();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_NativeContextStatsMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_vtable {
        destroy: MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let array_buffer = ArrayBuffer::New_usize(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            1000,
            backing_store_initialization_mode::kZeroInitialized,
        );
        let i_array_buffer =
            Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const array_buffer), false);
        let mut stats = NativeContextStats::new();
        let _stats = rt::guard(&raw mut stats);
        NativeContextStats::IncrementSize(
            &raw mut stats,
            HeapObject::ptr(
                &raw const (*WithInternalIsolateMixin_091f::native_context(
                    this as *const WithInternalIsolateMixin_091f,
                )
                .op_arrow()
                .op_arrow()
                .op_arrow())
                .base
                .base,
            ),
            HeapObject::map(&raw const (*i_array_buffer.op_arrow().op_arrow().op_arrow()).base.base.base.base),
            i_array_buffer.op_deref().base,
            10,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1010u".as_ptr(),
                c"stats.Get(native_context()->ptr())".as_ptr(),
                &1010,
                &NativeContextStats::Get(
                    &raw const stats,
                    HeapObject::ptr(
                        &raw const (*WithInternalIsolateMixin_091f::native_context(
                            this as *const WithInternalIsolateMixin_091f,
                        )
                        .op_arrow()
                        .op_arrow()
                        .op_arrow())
                        .base
                        .base,
                    ),
                ),
            );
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
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_test_info_() {
    *MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abee);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextStatsArrayBuffers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_abee::release({
                *t_4.p() = make_unique_8f2f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsExternalString_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsExternalString_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsExternalString_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsExternalString_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsExternalString_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsExternalString_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_NativeContextStatsExternalString_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_NativeContextStatsExternalString_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_NativeContextStatsExternalString_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_NativeContextStatsExternalString_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_NativeContextStatsExternalString_Test_vtable {
        destroy: MemoryMeasurementTest_NativeContextStatsExternalString_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_NativeContextStatsExternalString_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_NativeContextStatsExternalString_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_NativeContextStatsExternalString_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextStatsExternalString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let c_source: *const i8 = c"0123456789".as_ptr();
        let two_byte_source = AsciiToTwoByteString(c_source);
        let resource: *mut TestResource = rt::new_at(
            rt::operator_new(size_of::<TestResource>()) as *mut TestResource,
            TestResource::new(two_byte_source),
        );
        let string = MaybeLocal_String_::ToLocalChecked(&mut String_::NewExternalTwoByte(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            resource as *mut String__ExternalStringResource,
        ));
        let i_string = Utils::OpenDirectHandle_String__ptr(Local_String_::op_deref(&raw const string), false);
        let mut stats = NativeContextStats::new();
        let _stats = rt::guard(&raw mut stats);
        NativeContextStats::IncrementSize(
            &raw mut stats,
            HeapObject::ptr(
                &raw const (*WithInternalIsolateMixin_091f::native_context(
                    this as *const WithInternalIsolateMixin_091f,
                )
                .op_arrow()
                .op_arrow()
                .op_arrow())
                .base
                .base,
            ),
            HeapObject::map(&raw const (*i_string.op_arrow().op_arrow().op_arrow()).base.base.base),
            i_string.op_deref().base,
            10,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"10u + 10u * 2".as_ptr(),
                c"stats.Get(native_context()->ptr())".as_ptr(),
                &(10 + 10 * 2),
                &NativeContextStats::Get(
                    &raw const stats,
                    HeapObject::ptr(
                        &raw const (*WithInternalIsolateMixin_091f::native_context(
                            this as *const WithInternalIsolateMixin_091f,
                        )
                        .op_arrow()
                        .op_arrow()
                        .op_arrow())
                        .base
                        .base,
                    ),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
    }
}

pub static MemoryMeasurementTest_NativeContextStatsExternalString_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_NativeContextStatsExternalString_Test_test_info_() {
    *MemoryMeasurementTest_NativeContextStatsExternalString_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea75);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NativeContextStatsExternalString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    203,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                203,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                203,
            ),
            unique_ptr_ea75::release({
                *t_4.p() = make_unique_aa79();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_NativeContextStatsExternalString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test {
    pub base: WithIsolateScopeMixin_daf8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_vtable {
        destroy: MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_daf8::ctor(this as *mut WithIsolateScopeMixin_daf8);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut delays = vector_f64::new();
        let _delays = rt::guard(&raw mut delays);
        for _ in 0..10i32 {
            Isolate::MeasureMemory(
                WithIsolateMixin_f343::v8_isolate(this as *const WithIsolateMixin_f343),
                __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new_9ad1(
                    &mut rt::scoped(make_unique_MockMeasureMemoryDelegate_0()).0,
                ),
                measure_memory_execution::kDefault,
            );
            vector_f64::__Cr_push_back_f64_ref_12cf7(
                &raw mut delays,
                &mut MockPlatform::Delay(WithMockPlatformMixin_TestWithPlatform::mock_platform(
                    this as *mut WithMockPlatformMixin_TestWithPlatform,
                )),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(MockPlatform::PendingTask(
                        WithMockPlatformMixin_TestWithPlatform::mock_platform(
                            this as *mut WithMockPlatformMixin_TestWithPlatform,
                        ),
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                                __size_: 56,
                            },
                            220,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mock_platform().PendingTask()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            MockPlatform::PerformTask(WithMockPlatformMixin_TestWithPlatform::mock_platform(
                this as *mut WithMockPlatformMixin_TestWithPlatform,
            ));
        }
        sort___wrap_iter_f64_ptr(vector_f64::begin(&raw mut delays), vector_f64::end(&raw mut delays));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_f64_f64(
                &raw mut gtest_ar,
                c"delays[0]".as_ptr(),
                c"delays.back()".as_ptr(),
                vector_f64::op_index(&raw mut delays, 0),
                vector_f64::back(&raw mut delays),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_test_info_() {
    *MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_977c);
        string::ctor_0(t_1.p(), c"MemoryMeasurementWithMockPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomizedTimeout".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_1301(),
            SuiteApiResolver_2e3c::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver_2e3c::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_977c::release({
                *t_4.p() = make_unique_bb63();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_daf8::dtor(this as *mut WithIsolateScopeMixin_daf8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test {
    pub base: WithIsolateScopeMixin_daf8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_vtable {
        destroy: MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithIsolateScopeMixin_daf8::ctor(this as *mut WithIsolateScopeMixin_daf8);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Isolate::MeasureMemory(
            WithIsolateMixin_f343::v8_isolate(this as *const WithIsolateMixin_f343),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new_9ad1(
                &mut rt::scoped(make_unique_MockMeasureMemoryDelegate_0()).0,
            ),
            measure_memory_execution::kLazy,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MockPlatform::PendingTask(
                    WithMockPlatformMixin_TestWithPlatform::mock_platform(
                        this as *mut WithMockPlatformMixin_TestWithPlatform,
                    ),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                        },
                        230,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"mock_platform().PendingTask()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_test_info_() {
    *MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0405);
        string::ctor_0(t_1.p(), c"MemoryMeasurementWithMockPlatformTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LazyMemoryMeasurement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTypeId_1301(),
            SuiteApiResolver_2e3c::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver_2e3c::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_0405::release({
                *t_4.p() = __Cr_make_unique_c9ba_712_9c9ba();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WithIsolateScopeMixin_daf8::dtor(this as *mut WithIsolateScopeMixin_daf8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_PartiallyInitializedJSFunction_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedJSFunction_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedJSFunction_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedJSFunction_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedJSFunction_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedJSFunction_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_PartiallyInitializedJSFunction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_vtable {
        destroy: MemoryMeasurementTest_PartiallyInitializedJSFunction_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_PartiallyInitializedJSFunction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_PartiallyInitializedJSFunction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_PartiallyInitializedJSFunction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        // Use indirect handles across EmptyMessageQueues()'s stackless GC task.
        let js_function = Factory::NewFunctionForTesting(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
            DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                    as *mut FactoryBase_Factory,
                c"test".as_ptr(),
                allocation_type::kYoung,
            )),
        );
        let context = Handle_Context::new_Tagged_Context_Isolate_ptr(
            JSFunction::context(js_function.op_arrow().op_arrow()),
            isolate,
        );
        // 1. Start simulating deserialization.
        crate::src::execution::isolate::Isolate::RegisterDeserializerStarted(isolate);
        // 2. Set the context field to the uninitialized sentinel.
        TaggedField_Object_20::store(
            js_function.op_deref().base,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        Isolate::MeasureMemory(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new_9ad1(
                &mut rt::scoped(make_unique_MockMeasureMemoryDelegate_0()).0,
            ),
            measure_memory_execution::kEager,
        );
        WithIsolateScopeMixin_0583::EmptyMessageQueues(this as *mut WithIsolateScopeMixin_0583);
        // 4. Restore the value and complete deserialization.
        TaggedField_Object_20::store(
            js_function.op_deref().base,
            Tagged_Object::new_TaggedImpl_1_usize(context.op_deref().base.base),
        );
        crate::src::execution::isolate::Isolate::RegisterDeserializerFinished(isolate);
    }
}

pub static MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_test_info_() {
    *MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1d6c_71d6c);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PartiallyInitializedJSFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    233,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                233,
            ),
            __Cr_unique_ptr_1d6c_71d6c::release({
                *t_4.p() = make_unique_c904();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_PartiallyInitializedJSFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_PartiallyInitializedContext_Test {
    pub base: TestWithHeapInternalsAndContext,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_PartiallyInitializedContext_Test_vtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedContext_Test),
    pub delete: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedContext_Test),
    pub SetUp: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedContext_Test),
    pub TearDown: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedContext_Test),
    pub TestBody: unsafe fn(*mut MemoryMeasurementTest_PartiallyInitializedContext_Test),
    pub Setup: unsafe fn(
        *mut MemoryMeasurementTest_PartiallyInitializedContext_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static MemoryMeasurementTest_PartiallyInitializedContext_Test_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTest_PartiallyInitializedContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTest_PartiallyInitializedContext_Test_vtable {
        destroy: MemoryMeasurementTest_PartiallyInitializedContext_Test::dtor,
        delete: |p0| unsafe {
            MemoryMeasurementTest_PartiallyInitializedContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MemoryMeasurementTest_PartiallyInitializedContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl MemoryMeasurementTest_PartiallyInitializedContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternalsAndContext::ctor(this as *mut TestWithHeapInternalsAndContext);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_PartiallyInitializedContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583);
        let scope_info = DirectHandle_ScopeInfo::new_ScopeInfo(FactoryBase_Factory::global_this_binding_scope_info(
            WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f)
                as *mut FactoryBase_Factory,
        ));
        let context = indirect_handle_Context(
            Factory::NewScriptContext(
                WithInternalIsolateMixin_091f::factory(this as *const WithInternalIsolateMixin_091f),
                WithInternalIsolateMixin_091f::native_context(this as *const WithInternalIsolateMixin_091f),
                scope_info,
            ),
            isolate,
        );
        let map = Handle_Map::new_Tagged_Map_Isolate_ptr(
            HeapObject::map(context.op_arrow().op_arrow() as *const HeapObject),
            isolate,
        );
        let saved_native_context =
            Handle_NativeContext::new_Tagged_NativeContext(Map::native_context(map.op_arrow().op_arrow()), isolate);
        // 1. Start simulating deserialization.
        crate::src::execution::isolate::Isolate::RegisterDeserializerStarted(isolate);
        // 2. Set the native context field to the uninitialized sentinel.
        TaggedField_Object_20::store(
            map.op_deref().base,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        Isolate::MeasureMemory(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::new_9ad1(
                &mut rt::scoped(make_unique_MockMeasureMemoryDelegate_0()).0,
            ),
            measure_memory_execution::kEager,
        );
        WithIsolateScopeMixin_0583::EmptyMessageQueues(this as *mut WithIsolateScopeMixin_0583);
        // 4. Restore the value and complete deserialization.
        TaggedField_Object_20::store(
            map.op_deref().base,
            Tagged_Object::new_TaggedImpl_1_usize(saved_native_context.op_deref().base.base),
        );
        crate::src::execution::isolate::Isolate::RegisterDeserializerFinished(isolate);
    }
}

pub static MemoryMeasurementTest_PartiallyInitializedContext_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_PartiallyInitializedContext_Test_test_info_() {
    *MemoryMeasurementTest_PartiallyInitializedContext_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1da);
        string::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PartiallyInitializedContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternalsAndContext(),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver_TestWithHeapInternalsAndContext::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_e1da::release({
                *t_4.p() = make_unique_2f54();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTest_PartiallyInitializedContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithHeapInternalsAndContext::dtor(this as *mut TestWithHeapInternalsAndContext);
    }
}
