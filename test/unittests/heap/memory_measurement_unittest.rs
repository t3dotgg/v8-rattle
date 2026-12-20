// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-measurement-unittest.cc

use crate::include::libplatform::libplatform::{idle_task_support, priority_mode};
use crate::include::v8_array_buffer::{ArrayBuffer, backing_store_initialization_mode};
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, Task, TaskPriority, TaskRunner,
    Task_vtable, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{
    String_, String__ExternalStringResource, String__ExternalStringResourceBase,
    String__ExternalStringResourceBase_SharedMemoryUsageRecorder,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegate_Result_, measure_memory_execution};
use crate::lib::__algorithm::sort::sort___wrap_iter_f64_ptr;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_1d6c_71d6c, __Cr_unique_ptr_MeasureMemoryDelegate_1f441,
    __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_TracingController_f7ec3, make_unique_T_712, op_eq, unique_ptr_0405,
    unique_ptr_6a11, unique_ptr_8bfe, unique_ptr_977c, unique_ptr_IdleTask, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority, unique_ptr_abee, unique_ptr_bb1e,
    unique_ptr_e1da, unique_ptr_ea75, unique_ptr_f9bc,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_f64;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{PtrComprCageBase, allocation_type};
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_Isolate_ptr};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::tagged_field::TaggedField;
use crate::src::utils::allocation::internal_DeleteArray_T_63_f1433;
use crate::test_::unittests::copies::lib::__memory::shared_ptr::__Cr_make_shared_MockTaskRunner_0_684_eb3eb;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_1ce28, __Cr_source_location___impl_value_f5b4f,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_f64_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_1301, GetTypeId_TestWithHeapInternalsAndContext,
};
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    AsciiToTwoByteString, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin,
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
    CodeLocation, SuiteApiResolver, SuiteApiResolver_2e3c, TestFactoryBase, TestFactoryImpl,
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
        internal_DeleteArray_T_63_f1433::<u16>((*this).data_);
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
    pub unsafe fn ShouldMeasure(this: *mut Self, context: Local<Context>) -> bool { true }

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
        let mut this = Self { base: TaskRunner::new(), delay_: -1.0, task_: __Cr_unique_ptr_Task_abff1::new_157() };
        this.base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).task_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(&raw mut (*this).task_, &raw mut task);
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
        !op_eq::<Task, __Cr_default_delete_b7b17<Task>>((*this).task_, std::ptr::null_mut::<rt::c_void>())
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
    pub task_runner_: shared_ptr<MockTaskRunner>,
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
    pub GetForegroundTaskRunner: unsafe fn(*mut MockPlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner>,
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
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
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
        <shared_ptr<MockTaskRunner>>::dtor(&raw mut (*this).task_runner_);
        DefaultPlatform::dtor(this as *mut DefaultPlatform);
    }

    #[inline]
    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        p1: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::__Cr_new_T_407_d4e4d::<MockTaskRunner>((*this).task_runner_)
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
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WithMockPlatformMixin_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        MockPlatform::ctor(
            &raw mut (*this).mock_platform_,
            WithDefaultPlatformMixin::<Test>::platform(this as *const WithDefaultPlatformMixin<Test>),
        );
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MockPlatform { &raw mut (*this).mock_platform_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let global = DirectHandle::<JSGlobalObject>::internal_new_T_Isolate_ptr_439a9(NativeContext::global_object(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow()), WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NativeContextInferrer::Infer(
                    &raw mut inferrer,
                    PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                        WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    )),
                    HeapObject::map(global.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
                    global.internal_op_deref_const_6bcd5().base,
                    &raw mut inferred_context,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"native_context()->ptr()".as_ptr(), c"inferred_context".as_ptr(), &HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), &raw const inferred_context);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb1e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NativeContextInferrerGlobalObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 154);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 154), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 154), unique_ptr_bb1e::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test>>(TestFactoryImpl::<MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test>::internal_new_a0fe3());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_NativeContextInferrerGlobalObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerJSFunction_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextInferrerJSFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let function = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::RunJS::<
            HeapObject,
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>,
            c"(function () { return 1; })".as_ptr(),
        ));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NativeContextInferrer::Infer(
                    &raw mut inferrer,
                    PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                        WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    )),
                    HeapObject::map(function.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    function.internal_op_deref_const_e170f(),
                    &raw mut inferred_context,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"native_context()->ptr()".as_ptr(), c"inferred_context".as_ptr(), &HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), &raw const inferred_context);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6a11);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NativeContextInferrerJSFunction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 164);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 164), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 164), unique_ptr_6a11::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_NativeContextInferrerJSFunction_Test>>(TestFactoryImpl::<MemoryMeasurementTest_NativeContextInferrerJSFunction_Test>::internal_new_4036b());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_NativeContextInferrerJSFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextInferrerJSObject_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextInferrerJSObject_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::RunJS::<
            HeapObject,
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>,
            c"({a : 10})".as_ptr(),
        ));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(NativeContextInferrer::Infer(
                    &raw mut inferrer,
                    PtrComprCageBase::new_Isolate_ptr(WithIsolateScopeMixin::<
                        WithIsolateMixin_WithCppHeap_TestWithPlatform,
                    >::i_isolate(
                        this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                    )),
                    HeapObject::map(object.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()),
                    object.internal_op_deref_const_e170f(),
                    &raw mut inferred_context,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        179,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"native_context()->ptr()".as_ptr(), c"inferred_context".as_ptr(), &HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), &raw const inferred_context);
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8bfe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NativeContextInferrerJSObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 174);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 174), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 174), unique_ptr_8bfe::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_NativeContextInferrerJSObject_Test>>(TestFactoryImpl::<MemoryMeasurementTest_NativeContextInferrerJSObject_Test>::internal_new_8281e());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_NativeContextInferrerJSObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsMerge_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextStatsMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object = DirectHandle::<HeapObject>::internal_new_T_674_f08ef(WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        >::RunJS::<
            HeapObject,
            WithCppHeap<WithDefaultPlatformMixin<Test>>,
            0,
        >(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>,
            c"({a : 10})".as_ptr(),
        ));
        let mut stats1 = NativeContextStats::new();
        let _stats1 = rt::guard(&raw mut stats1);
        let mut stats2 = NativeContextStats::new();
        let _stats2 = rt::guard(&raw mut stats2);
        NativeContextStats::IncrementSize(&raw mut stats1, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), HeapObject::map(object.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()), object.internal_op_deref_const_e170f(), 10);
        NativeContextStats::IncrementSize(&raw mut stats2, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), HeapObject::map(object.op_arrow().internal_op_arrow_const_3ce6b().op_arrow()), object.internal_op_deref_const_e170f(), 20);
        NativeContextStats::Merge(&raw mut stats1, &raw const stats2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"30u".as_ptr(), c"stats1.Get(native_context()->ptr())".as_ptr(), &30, &NativeContextStats::Get(&raw const stats1, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)));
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f9bc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NativeContextStatsMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 183);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 183), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 183), unique_ptr_f9bc::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_NativeContextStatsMerge_Test>>(TestFactoryImpl::<MemoryMeasurementTest_NativeContextStatsMerge_Test>::internal_new_7bf9f());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_NativeContextStatsMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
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
            Utils::OpenDirectHandle_ArrayBuffer_ptr(Local::<ArrayBuffer>::op_deref(&raw const array_buffer), false);
        let mut stats = NativeContextStats::new();
        let _stats = rt::guard(&raw mut stats);
        NativeContextStats::IncrementSize(&raw mut stats, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), HeapObject::map(i_array_buffer.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), i_array_buffer.internal_op_deref_const_6bcd5().base, 10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"1010u".as_ptr(), c"stats.Get(native_context()->ptr())".as_ptr(), &1010, &NativeContextStats::Get(&raw const stats, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)));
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_abee);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NativeContextStatsArrayBuffers".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 192);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 192), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 192), unique_ptr_abee::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test>>(TestFactoryImpl::<MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test>::internal_new_a7587());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_NativeContextStatsArrayBuffers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_NativeContextStatsExternalString_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_NativeContextStatsExternalString_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let c_source: *const i8 = c"0123456789".as_ptr();
        let two_byte_source = AsciiToTwoByteString(c_source);
        let resource = rt::new_at(
            rt::operator_new(size_of::<TestResource>()) as *mut TestResource,
            TestResource::new(two_byte_source),
        );
        let string = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewExternalTwoByte(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            resource as *mut String__ExternalStringResource,
        ));
        let i_string = Utils::OpenDirectHandle_String__ptr(Local::<String_>::op_deref(&raw const string), false);
        let mut stats = NativeContextStats::new();
        let _stats = rt::guard(&raw mut stats);
        NativeContextStats::IncrementSize(&raw mut stats, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), HeapObject::map(i_string.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject), i_string.internal_op_deref_const_6bcd5().base, 10);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(&raw mut gtest_ar, c"10u + 10u * 2".as_ptr(), c"stats.Get(native_context()->ptr())".as_ptr(), &(10 + 10 * 2), &NativeContextStats::Get(&raw const stats, HeapObject::ptr(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>).op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject)));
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea75);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"NativeContextStatsExternalString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 203);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 203), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 203), unique_ptr_ea75::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_NativeContextStatsExternalString_Test>>(TestFactoryImpl::<MemoryMeasurementTest_NativeContextStatsExternalString_Test>::internal_new_a2091());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_NativeContextStatsExternalString_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>,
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
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>::v8_ctor_61267(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut delays = vector_f64::new();
        let _delays = rt::guard(&raw mut delays);
        for _ in 0..10i32 {
            Isolate::MeasureMemory(
                <WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>::v8_isolate(
                    this as *const WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>,
                ),
                __Cr_unique_ptr_MeasureMemoryDelegate_1f441::__Cr_new_T_192_5224d::<MockMeasureMemoryDelegate>(
                    &mut rt::scoped(make_unique_T_712::<MockMeasureMemoryDelegate>(MockMeasureMemoryDelegate::new())).0,
                ),
                measure_memory_execution::kDefault,
            );
            vector_f64::__Cr_push_back_T_780bf(
                &raw mut delays,
                MockPlatform::Delay(WithMockPlatformMixin_TestWithPlatform::mock_platform(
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
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            220,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_977c);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"MemoryMeasurementWithMockPlatformTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomizedTimeout".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            GetTypeId_1301(),
            SuiteApiResolver_2e3c::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver_2e3c::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                215,
            ),
            unique_ptr_977c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test>,
                >(TestFactoryImpl::<
                    MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test,
                >::internal_new_be7a6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementWithMockPlatformTest_RandomizedTimeout_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>::v8_dtor_918f5(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>,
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
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>::v8_ctor_61267(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        Isolate::MeasureMemory(
            <WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>::v8_isolate(
                this as *const WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>,
            ),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::__Cr_new_T_192_5224d::<MockMeasureMemoryDelegate>(
                &mut rt::scoped(make_unique_T_712::<MockMeasureMemoryDelegate>(MockMeasureMemoryDelegate::new())).0,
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        230,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0405);
        <basic_string<i8>>::ctor_0(
            t_1.p(),
            c"MemoryMeasurementWithMockPlatformTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LazyMemoryMeasurement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTypeId_1301(),
            SuiteApiResolver_2e3c::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver_2e3c::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_0405::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test>,
                >(TestFactoryImpl::<
                    MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test,
                >::internal_new_8a1b0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementWithMockPlatformTest_LazyMemoryMeasurement_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>::v8_dtor_918f5(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin_TestWithPlatform>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_PartiallyInitializedJSFunction_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        // Use indirect handles across EmptyMessageQueues()'s stackless GC task.
        let js_function = Factory::NewFunctionForTesting(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), DirectHandle::<crate::src::objects::string::String_>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>) as *mut FactoryBase<Factory>, c"test".as_ptr(), allocation_type::kYoung)));
        let context = Handle::<crate::src::objects::contexts::Context>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::context(js_function.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // 1. Start simulating deserialization.
        crate::src::execution::isolate::Isolate::RegisterDeserializerStarted(isolate);
        // 2. Set the context field to the uninitialized sentinel.
        <TaggedField<Object, 20>>::store_Tagged_Object::<20>(
            js_function.internal_op_deref_const_a21ff().base,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        Isolate::MeasureMemory(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::__Cr_new_T_192_5224d::<MockMeasureMemoryDelegate>(
                &mut rt::scoped(make_unique_T_712::<MockMeasureMemoryDelegate>(MockMeasureMemoryDelegate::new())).0,
            ),
            measure_memory_execution::kEager,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        // 4. Restore the value and complete deserialization.
        <TaggedField<Object, 20>>::store_Tagged_Object::<20>(
            js_function.internal_op_deref_const_a21ff().base,
            Tagged_Object::new_TaggedImpl_1_usize(context.internal_op_deref_const_a21ff().base.base),
        );
        crate::src::execution::isolate::Isolate::RegisterDeserializerFinished(isolate);
    }
}

pub static MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_test_info_() {
    *MemoryMeasurementTest_PartiallyInitializedJSFunction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1d6c_71d6c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"PartiallyInitializedJSFunction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 233);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 233), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 233), __Cr_unique_ptr_1d6c_71d6c::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_PartiallyInitializedJSFunction_Test>>(TestFactoryImpl::<MemoryMeasurementTest_PartiallyInitializedJSFunction_Test>::internal_new_947ca());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_PartiallyInitializedJSFunction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTest_PartiallyInitializedContext_Test {
    pub base: WithContextMixin<TestWithHeapInternals>,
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
        WithContextMixin::<TestWithHeapInternals>::v8_ctor_33983(this as *mut WithContextMixin<TestWithHeapInternals>);
        *(this as *mut *const rt::Table) =
            &raw const MemoryMeasurementTest_PartiallyInitializedContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        let scope_info = DirectHandle::<ScopeInfo>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_global_this_binding_scope_info_9a825(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            >::factory::<
                WithCppHeap<WithDefaultPlatformMixin<Test>>,
            >(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
                >,
            )
                as *mut FactoryBase<Factory>),
        );
        let context = indirect_handle_Isolate_ptr::<crate::src::objects::contexts::Context>(Factory::NewScriptContext(WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::factory::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::native_context::<WithCppHeap<WithDefaultPlatformMixin<Test>>>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>), scope_info), isolate);
        let map = Handle::<Map>::internal_new_T_Isolate_ptr_8d6f3(
            HeapObject::map(context.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject),
            isolate,
        );
        let saved_native_context = Handle::<NativeContext>::internal_new_T_Isolate_ptr_8d6f3(
            Map::native_context(map.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        // 1. Start simulating deserialization.
        crate::src::execution::isolate::Isolate::RegisterDeserializerStarted(isolate);
        // 2. Set the native context field to the uninitialized sentinel.
        <TaggedField<Object, 20>>::store_Tagged_Object::<20>(
            map.internal_op_deref_const_a21ff().base,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        Isolate::MeasureMemory(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            __Cr_unique_ptr_MeasureMemoryDelegate_1f441::__Cr_new_T_192_5224d::<MockMeasureMemoryDelegate>(
                &mut rt::scoped(make_unique_T_712::<MockMeasureMemoryDelegate>(MockMeasureMemoryDelegate::new())).0,
            ),
            measure_memory_execution::kEager,
        );
        WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::EmptyMessageQueues(
            this as *mut WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        );
        // 4. Restore the value and complete deserialization.
        <TaggedField<Object, 20>>::store_Tagged_Object::<20>(
            map.internal_op_deref_const_a21ff().base,
            Tagged_Object::new_TaggedImpl_1_usize(saved_native_context.internal_op_deref_const_a21ff().base.base),
        );
        crate::src::execution::isolate::Isolate::RegisterDeserializerFinished(isolate);
    }
}

pub static MemoryMeasurementTest_PartiallyInitializedContext_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MemoryMeasurementTest_PartiallyInitializedContext_Test_test_info_() {
    *MemoryMeasurementTest_PartiallyInitializedContext_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e1da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(t_1.live(), c"PartiallyInitializedContext".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 256);
            t_2.live()
        }, GetTypeId_TestWithHeapInternalsAndContext(), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 256), SuiteApiResolver::<WithContextMixin<TestWithHeapInternals>>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 256), unique_ptr_e1da::release({
            *t_4.p() = make_unique_T_712::<TestFactoryImpl<MemoryMeasurementTest_PartiallyInitializedContext_Test>>(TestFactoryImpl::<MemoryMeasurementTest_PartiallyInitializedContext_Test>::internal_new_1a806());
            t_4.live()
        }) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTest_PartiallyInitializedContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithContextMixin::<TestWithHeapInternals>::v8_dtor_0d950(this as *mut WithContextMixin<TestWithHeapInternals>);
    }
}
