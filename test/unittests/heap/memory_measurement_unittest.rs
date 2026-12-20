// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-measurement-unittest.cc

use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, New};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder, String};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegateResult, MeasureMemoryExecution};
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::memory::{
    Delete, UniquePtrMemoryMeasurementTestNativeContextInferrerGlobalObjectTest,
    UniquePtrMemoryMeasurementTestNativeContextInferrerJSFunctionTest,
    UniquePtrMemoryMeasurementTestNativeContextInferrerJSObjectTest,
    UniquePtrMemoryMeasurementTestNativeContextStatsArrayBuffersTest,
    UniquePtrMemoryMeasurementTestNativeContextStatsExternalStringTest,
    UniquePtrMemoryMeasurementTestNativeContextStatsMergeTest,
    UniquePtrMemoryMeasurementTestPartiallyInitializedContextTest,
    UniquePtrMemoryMeasurementTestPartiallyInitializedJSFunctionTest,
    UniquePtrMemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest,
    UniquePtrMemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest, allocator, default_delete, eq_unique_ptr,
    make_shared_2, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_not_null, unreachable};
use crate::src::common::globals::{AllocationType, PtrComprCageBase};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_with_isolate};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::objects::contexts;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::tagged_field::TaggedField;
use crate::src::utils::allocation::delete_array;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_182_VALUE, SOURCE_LOCATION_IMPL_218_VALUE,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals_and_context, get_type_id_test_with_platform_with_mock_platform_mixin,
};
use crate::test_::unittests::heap::heap_utils::WithCppHeap;
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixinWithCppHeap,
    WithIsolateMixin, WithIsolateScopeMixin, ascii_to_two_byte_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResource {
    pub base: ExternalStringResource,
    pub data: *mut u16,
    pub length: usize,
}

impl TestResource {
    #[inline]
    pub unsafe fn new(data: *mut u16) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length: 0 };
        this.base.base.vptr = rt::table!(TEST_RESOURCE_VTABLE);
        while *data.add(this.length) != 0 {
            this.length = this.length.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(TEST_RESOURCE_VTABLE);
        delete_array::<u16>((*this).data);
        ExternalStringResource::destroy(this as *mut ExternalStringResource);
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u16 { (*this).data }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { (*this).length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResourceVtable {
    pub destroy: unsafe fn(*mut TestResource),
    pub delete: unsafe fn(*mut TestResource),
    pub is_cacheable: unsafe fn(*const TestResource) -> bool,
    pub unaccount: unsafe fn(*mut TestResource, *mut Isolate),
    pub estimate_memory_usage: unsafe fn(*const TestResource) -> usize,
    pub estimate_shared_memory_usage: unsafe fn(*const TestResource, *mut SharedMemoryUsageRecorder),
    pub dispose: unsafe fn(*mut TestResource),
    pub lock: unsafe fn(*const TestResource),
    pub unlock: unsafe fn(*const TestResource),
    pub data: unsafe fn(*const TestResource) -> *const u16,
    pub length: unsafe fn(*const TestResource) -> usize,
}

pub static TEST_RESOURCE_VTABLE: rt::Const<(rt::VTable<TestResourceVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestResourceVtable {
        destroy: TestResource::destroy,
        delete: |p0| unsafe {
            TestResource::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_cacheable: |p0| unsafe { ExternalStringResourceBase::is_cacheable(p0 as *const ExternalStringResourceBase) },
        unaccount: |p0, p1| unsafe { ExternalStringResourceBase::unaccount(p0 as *mut ExternalStringResourceBase, p1) },
        estimate_memory_usage: |p0| unsafe {
            ExternalStringResourceBase::estimate_memory_usage(p0 as *const ExternalStringResourceBase)
        },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            ExternalStringResourceBase::estimate_shared_memory_usage(p0 as *const ExternalStringResourceBase, p1)
        },
        dispose: |p0| unsafe { ExternalStringResourceBase::dispose(p0 as *mut ExternalStringResourceBase) },
        lock: |p0| unsafe { ExternalStringResourceBase::lock(p0 as *const ExternalStringResourceBase) },
        unlock: |p0| unsafe { ExternalStringResourceBase::unlock(p0 as *const ExternalStringResourceBase) },
        data: TestResource::data,
        length: TestResource::length,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockMeasureMemoryDelegate {
    pub base: MeasureMemoryDelegate,
}

impl MockMeasureMemoryDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MeasureMemoryDelegate::new() };
        this.base.vptr = rt::table!(MOCK_MEASURE_MEMORY_DELEGATE_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockMeasureMemoryDelegateVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MeasureMemoryDelegate::destroy(this as *mut MeasureMemoryDelegate); }
}

rt::forward!(MockMeasureMemoryDelegate as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MockMeasureMemoryDelegate {
    #[inline]
    pub unsafe fn should_measure(this: *mut Self, context: Local<Context>) -> bool { true }

    #[inline]
    pub unsafe fn measurement_complete(this: *mut Self, result: MeasureMemoryDelegateResult) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockMeasureMemoryDelegateVtable {
    pub destroy: unsafe fn(*mut MockMeasureMemoryDelegate),
    pub delete: unsafe fn(*mut MockMeasureMemoryDelegate),
    pub should_measure: unsafe fn(*mut MockMeasureMemoryDelegate, usize) -> bool,
    pub measurement_complete: unsafe fn(*mut MockMeasureMemoryDelegate, MeasureMemoryDelegateResult),
}

pub static MOCK_MEASURE_MEMORY_DELEGATE_VTABLE: rt::Const<(rt::VTable<MockMeasureMemoryDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockMeasureMemoryDelegateVtable {
            destroy: MockMeasureMemoryDelegate::destroy,
            delete: |p0| unsafe {
                MockMeasureMemoryDelegate::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            should_measure: |p0, p1| unsafe { MockMeasureMemoryDelegate::should_measure(p0, rt::same_bytes(p1)) },
            measurement_complete: MockMeasureMemoryDelegate::measurement_complete,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
}

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TaskRunner::new(), delay: -1.0, task: unique_ptr::<Task, default_delete<Task>>::new() };
        this.base.vptr = rt::table!(MOCK_TASK_RUNNER_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const MockTaskRunnerVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_TASK_RUNNER_VTABLE);
        unique_ptr::<Task, default_delete<Task>>::destroy::<(), (), ()>(&raw mut (*this).task);
        TaskRunner::destroy(this as *mut TaskRunner);
    }
}

rt::forward!(MockTaskRunner as New: new() -> Self = Self::new);
rt::forward!(MockTaskRunner as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unique_ptr::<Task, default_delete<Task>>::assign_move::<(), (), ()>(&raw mut (*this).task, &raw mut task);
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_218_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        (*this).delay = delay_in_seconds;
        TaskRunner::post_task(
            this as *mut TaskRunner,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_182_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        this: *mut Self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Self::post_delayed_task_impl(
            this,
            unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut task),
            delay_in_seconds,
            location,
        );
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        this: *mut Self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn pending_task(this: *const Self) -> bool {
        !eq_unique_ptr::<Task, default_delete<Task>>((*this).task, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn delay(this: *const Self) -> f64 { (*this).delay }

    #[inline]
    pub unsafe fn perform_task(this: *mut Self) {
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::<Task, default_delete<Task>>::new_move(&raw mut (*this).task));
        Task::run(task.arrow());
    }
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
    pub base: DefaultPlatform,
    pub default_platform: *mut Platform,
    pub task_runner: shared_ptr<MockTaskRunner>,
}

impl MockPlatform {
    #[inline]
    pub unsafe fn construct(this: *mut Self, default_platform: *mut Platform) {
        DefaultPlatform::construct(
            this as *mut DefaultPlatform,
            0,
            IdleTaskSupport::Disabled,
            unique_ptr::<TracingController, default_delete<TracingController>>::new(),
            PriorityMode::DontApply,
        );
        (*this).base.base.vptr = rt::table!(MOCK_PLATFORM_VTABLE);
        (*this).default_platform = default_platform;
        (*this).task_runner = make_shared_2::<MockTaskRunner>();
        check_not_null!((*this).default_platform, c"(default_platform_) != nullptr");
        DefaultPlatform::ensure_background_task_runner_initialized(this as *mut DefaultPlatform);
        V8::set_platform_for_testing(this as *mut Platform);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MOCK_PLATFORM_VTABLE);
        if V8::get_current_platform() == this as *mut Platform {
            V8::set_platform_for_testing((*this).default_platform);
        }
        <shared_ptr<MockTaskRunner>>::destroy(&raw mut (*this).task_runner);
        DefaultPlatform::destroy(this as *mut DefaultPlatform);
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(
        this: *mut Self,
        p1: *mut Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner> {
        <shared_ptr<TaskRunner>>::from_shared_ptr_copy::<MockTaskRunner>((*this).task_runner)
    }

    #[inline]
    pub unsafe fn pending_task(this: *const Self) -> bool { MockTaskRunner::pending_task((*this).task_runner.arrow()) }

    #[inline]
    pub unsafe fn perform_task(this: *mut Self) { MockTaskRunner::perform_task((*this).task_runner.arrow()); }

    #[inline]
    pub unsafe fn delay(this: *const Self) -> f64 { MockTaskRunner::delay((*this).task_runner.arrow()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatformVtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub get_page_allocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MockPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MockPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MockPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut MockPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MockPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(*mut MockPlatform) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut MockPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockPlatform),
    pub get_high_allocation_throughput_observer: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MockPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl: unsafe fn(*mut MockPlatform, u8, usize, f64, *const SourceLocation),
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
        get_page_allocator: |p0| unsafe { DefaultPlatform::get_page_allocator(p0 as *mut DefaultPlatform) },
        get_thread_isolated_allocator: |p0| unsafe {
            DefaultPlatform::get_thread_isolated_allocator(p0 as *mut DefaultPlatform)
        },
        get_zero_segment_size: |p0| unsafe { DefaultPlatform::get_zero_segment_size(p0 as *mut DefaultPlatform) },
        on_critical_memory_pressure: |p0| unsafe { Platform::on_critical_memory_pressure(p0 as *mut Platform) },
        number_of_worker_threads: |p0| unsafe { DefaultPlatform::number_of_worker_threads(p0 as *mut DefaultPlatform) },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            MockPlatform::get_foreground_task_runner(p0, p1, TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { DefaultPlatform::idle_tasks_enabled(p0 as *mut DefaultPlatform, p1) },
        create_boostable_priority_scope: |p0| unsafe { Platform::create_boostable_priority_scope(p0 as *mut Platform) },
        create_blocking_scope: |p0, p1| unsafe {
            Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe {
            DefaultPlatform::monotonically_increasing_time(p0 as *mut DefaultPlatform)
        },
        current_clock_time_milliseconds: |p0| unsafe { Platform::current_clock_time_milliseconds(p0 as *mut Platform) },
        current_clock_time_millis: |p0| unsafe {
            DefaultPlatform::current_clock_time_millis(p0 as *mut DefaultPlatform)
        },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
        },
        get_stack_trace_printer: |p0| unsafe { DefaultPlatform::get_stack_trace_printer(p0 as *mut DefaultPlatform) },
        get_tracing_controller: |p0| unsafe { DefaultPlatform::get_tracing_controller(p0 as *mut DefaultPlatform) },
        dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
        get_high_allocation_throughput_observer: |p0| unsafe {
            Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::create_job_impl(
                p0 as *mut DefaultPlatform,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            DefaultPlatform::post_task_on_worker_thread_impl(
                p0 as *mut DefaultPlatform,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
            )
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            DefaultPlatform::post_delayed_task_on_worker_thread_impl(
                p0 as *mut DefaultPlatform,
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                p4,
            )
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixin {
    pub base: TestWithPlatform,
    pub mock_platform: MockPlatform,
}

impl WithMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        MockPlatform::destroy(&raw mut (*this).mock_platform);
        TestWithPlatform::destroy(this as *mut TestWithPlatform);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE);
        MockPlatform::construct(
            &raw mut (*this).mock_platform,
            TestWithPlatform::platform(this as *const TestWithPlatform),
        );
    }

    #[inline]
    pub unsafe fn mock_platform(this: *mut Self) -> *mut MockPlatform { &raw mut (*this).mock_platform }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithMockPlatformMixinVtable {
    pub destroy: unsafe fn(*mut WithMockPlatformMixin),
    pub delete: unsafe fn(*mut WithMockPlatformMixin),
    pub set_up: unsafe fn(*mut WithMockPlatformMixin),
    pub tear_down: unsafe fn(*mut WithMockPlatformMixin),
    pub test_body: unsafe fn(*mut WithMockPlatformMixin),
    pub setup: unsafe fn(*mut WithMockPlatformMixin) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(rt::VTable<WithMockPlatformMixinVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithMockPlatformMixinVtable {
            destroy: WithMockPlatformMixin::destroy,
            delete: |p0| unsafe {
                WithMockPlatformMixin::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerGlobalObjectTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestNativeContextInferrerGlobalObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let global =
            DirectHandle::<JSGlobalObject>::with_object(
                NativeContext::global_object(
                    WithInternalIsolateMixinWithCppHeap::native_context(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    )
                    .arrow()
                    .arrow()
                    .arrow(),
                ),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            );
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NativeContextInferrer::infer(
                        &raw mut inferrer,
                        PtrComprCageBase::from_isolate(WithIsolateScopeMixin::<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixin<
                                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                            >
                        )),
                        HeapObject::map(global.arrow().arrow().arrow() as *const HeapObject),
                        global.deref().base,
                        &raw mut inferred_context
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/memory-measurement-unittest.cc"),
                        160,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inferrer.Infer(i_isolate(), global->map(), *global, &inferred_context)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"native_context()->ptr()".as_ptr(),
                c"inferred_context".as_ptr(),
                &HeapObject::ptr(
                    WithInternalIsolateMixinWithCppHeap::native_context(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
                ),
                &raw const inferred_context,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NativeContextInferrerGlobalObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 154)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 154), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 154), UniquePtrMemoryMeasurementTestNativeContextInferrerGlobalObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryMeasurementTestNativeContextInferrerGlobalObjectTest>, UniquePtrMemoryMeasurementTestNativeContextInferrerGlobalObjectTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextInferrerGlobalObjectTest>::new_memory_measurement_test_native_context_inferrer_global_object_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTestNativeContextInferrerGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_GLOBAL_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerGlobalObjectTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerGlobalObjectTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerGlobalObjectTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerGlobalObjectTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerGlobalObjectTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerGlobalObjectTest),
    pub setup: unsafe fn(
        *mut MemoryMeasurementTestNativeContextInferrerGlobalObjectTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_GLOBAL_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestNativeContextInferrerGlobalObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestNativeContextInferrerGlobalObjectTestVtable {
        destroy: MemoryMeasurementTestNativeContextInferrerGlobalObjectTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestNativeContextInferrerGlobalObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestNativeContextInferrerGlobalObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerJSFunctionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestNativeContextInferrerJSFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let function = DirectHandle::<HeapObject>::from_handle(WithInternalIsolateMixinWithCppHeap::run_js(
            this as *mut WithInternalIsolateMixinWithCppHeap,
            c"(function () { return 1; })".as_ptr(),
        ));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NativeContextInferrer::infer(
                        &raw mut inferrer,
                        PtrComprCageBase::from_isolate(WithIsolateScopeMixin::<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixin<
                                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                            >
                        )),
                        HeapObject::map(function.arrow().arrow_heap_object().arrow()),
                        function.deref_heap_object(),
                        &raw mut inferred_context
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/memory-measurement-unittest.cc"),
                        170,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inferrer.Infer(i_isolate(), function->map(), *function, &inferred_context)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"native_context()->ptr()".as_ptr(),
                c"inferred_context".as_ptr(),
                &HeapObject::ptr(
                    WithInternalIsolateMixinWithCppHeap::native_context(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
                ),
                &raw const inferred_context,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        171,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_inferrer_js_function_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NativeContextInferrerJSFunction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 164)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 164), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 164), UniquePtrMemoryMeasurementTestNativeContextInferrerJSFunctionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryMeasurementTestNativeContextInferrerJSFunctionTest>, UniquePtrMemoryMeasurementTestNativeContextInferrerJSFunctionTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextInferrerJSFunctionTest>::new_memory_measurement_test_native_context_inferrer_js_function_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTestNativeContextInferrerJSFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerJSFunctionTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSFunctionTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSFunctionTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSFunctionTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSFunctionTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSFunctionTest),
    pub setup:
        unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestNativeContextInferrerJSFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestNativeContextInferrerJSFunctionTestVtable {
        destroy: MemoryMeasurementTestNativeContextInferrerJSFunctionTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestNativeContextInferrerJSFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestNativeContextInferrerJSFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerJSObjectTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestNativeContextInferrerJSObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = DirectHandle::<HeapObject>::from_handle(WithInternalIsolateMixinWithCppHeap::run_js(
            this as *mut WithInternalIsolateMixinWithCppHeap,
            c"({a : 10})".as_ptr(),
        ));
        let mut inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(NativeContextInferrer::infer(
                        &raw mut inferrer,
                        PtrComprCageBase::from_isolate(WithIsolateScopeMixin::<
                            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                        >::i_isolate(
                            this as *const WithIsolateScopeMixin<
                                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                            >
                        )),
                        HeapObject::map(object.arrow().arrow_heap_object().arrow()),
                        object.deref_heap_object(),
                        &raw mut inferred_context
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/memory-measurement-unittest.cc"),
                        179,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"inferrer.Infer(i_isolate(), object->map(), *object, &inferred_context)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"native_context()->ptr()".as_ptr(),
                c"inferred_context".as_ptr(),
                &HeapObject::ptr(
                    WithInternalIsolateMixinWithCppHeap::native_context(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    )
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
                ),
                &raw const inferred_context,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_inferrer_js_object_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NativeContextInferrerJSObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                174,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                174,
            ),
            UniquePtrMemoryMeasurementTestNativeContextInferrerJSObjectTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemoryMeasurementTestNativeContextInferrerJSObjectTest>,
                    UniquePtrMemoryMeasurementTestNativeContextInferrerJSObjectTest,
                >(TestFactoryImpl::<
                    MemoryMeasurementTestNativeContextInferrerJSObjectTest,
                >::new_memory_measurement_test_native_context_inferrer_js_object_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTestNativeContextInferrerJSObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerJSObjectTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSObjectTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSObjectTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSObjectTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSObjectTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSObjectTest),
    pub setup:
        unsafe fn(*mut MemoryMeasurementTestNativeContextInferrerJSObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestNativeContextInferrerJSObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestNativeContextInferrerJSObjectTestVtable {
        destroy: MemoryMeasurementTestNativeContextInferrerJSObjectTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestNativeContextInferrerJSObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestNativeContextInferrerJSObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextStatsMergeTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestNativeContextStatsMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object = DirectHandle::<HeapObject>::from_handle(WithInternalIsolateMixinWithCppHeap::run_js(
            this as *mut WithInternalIsolateMixinWithCppHeap,
            c"({a : 10})".as_ptr(),
        ));
        rt::scoped!(NativeContextStats, stats1 = NativeContextStats::new());
        rt::scoped!(NativeContextStats, stats2 = NativeContextStats::new());
        NativeContextStats::increment_size(
            &raw mut stats1,
            HeapObject::ptr(
                WithInternalIsolateMixinWithCppHeap::native_context(this as *const WithInternalIsolateMixinWithCppHeap)
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
            ),
            HeapObject::map(object.arrow().arrow_heap_object().arrow()),
            object.deref_heap_object(),
            10,
        );
        NativeContextStats::increment_size(
            &raw mut stats2,
            HeapObject::ptr(
                WithInternalIsolateMixinWithCppHeap::native_context(this as *const WithInternalIsolateMixinWithCppHeap)
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
            ),
            HeapObject::map(object.arrow().arrow_heap_object().arrow()),
            object.deref_heap_object(),
            20,
        );
        NativeContextStats::merge(&raw mut stats1, &raw const stats2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"30u".as_ptr(),
                c"stats1.Get(native_context()->ptr())".as_ptr(),
                &30,
                &NativeContextStats::get(
                    &raw const stats1,
                    HeapObject::ptr(
                        WithInternalIsolateMixinWithCppHeap::native_context(
                            this as *const WithInternalIsolateMixinWithCppHeap,
                        )
                        .arrow()
                        .arrow()
                        .arrow() as *const HeapObject,
                    ),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_stats_merge_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NativeContextStatsMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 183)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 183), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 183), UniquePtrMemoryMeasurementTestNativeContextStatsMergeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryMeasurementTestNativeContextStatsMergeTest>, UniquePtrMemoryMeasurementTestNativeContextStatsMergeTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextStatsMergeTest>::new_memory_measurement_test_native_context_stats_merge_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTestNativeContextStatsMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextStatsMergeTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsMergeTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsMergeTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsMergeTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsMergeTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsMergeTest),
    pub setup: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestNativeContextStatsMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestNativeContextStatsMergeTestVtable {
        destroy: MemoryMeasurementTestNativeContextStatsMergeTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestNativeContextStatsMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestNativeContextStatsMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextStatsArrayBuffersTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestNativeContextStatsArrayBuffersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let array_buffer = ArrayBuffer::make_usize(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            1000,
            BackingStoreInitializationMode::ZeroInitialized,
        );
        let i_array_buffer =
            Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const array_buffer));
        rt::scoped!(NativeContextStats, stats = NativeContextStats::new());
        NativeContextStats::increment_size(
            &raw mut stats,
            HeapObject::ptr(
                WithInternalIsolateMixinWithCppHeap::native_context(this as *const WithInternalIsolateMixinWithCppHeap)
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
            ),
            HeapObject::map(i_array_buffer.arrow().arrow().arrow() as *const HeapObject),
            i_array_buffer.deref().base,
            10,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1010u".as_ptr(),
                c"stats.Get(native_context()->ptr())".as_ptr(),
                &1010,
                &NativeContextStats::get(
                    &raw const stats,
                    HeapObject::ptr(
                        WithInternalIsolateMixinWithCppHeap::native_context(
                            this as *const WithInternalIsolateMixinWithCppHeap,
                        )
                        .arrow()
                        .arrow()
                        .arrow() as *const HeapObject,
                    ),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_stats_array_buffers_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NativeContextStatsArrayBuffers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                192,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrMemoryMeasurementTestNativeContextStatsArrayBuffersTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemoryMeasurementTestNativeContextStatsArrayBuffersTest>,
                    UniquePtrMemoryMeasurementTestNativeContextStatsArrayBuffersTest,
                >(TestFactoryImpl::<
                    MemoryMeasurementTestNativeContextStatsArrayBuffersTest,
                >::new_memory_measurement_test_native_context_stats_array_buffers_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTestNativeContextStatsArrayBuffersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextStatsArrayBuffersTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsArrayBuffersTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsArrayBuffersTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsArrayBuffersTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsArrayBuffersTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsArrayBuffersTest),
    pub setup:
        unsafe fn(*mut MemoryMeasurementTestNativeContextStatsArrayBuffersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestNativeContextStatsArrayBuffersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestNativeContextStatsArrayBuffersTestVtable {
        destroy: MemoryMeasurementTestNativeContextStatsArrayBuffersTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestNativeContextStatsArrayBuffersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestNativeContextStatsArrayBuffersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextStatsExternalStringTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestNativeContextStatsExternalStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let c_source: *const i8 = c"0123456789".as_ptr();
        let two_byte_source = ascii_to_two_byte_string(c_source);
        let resource = rt::new_at(
            rt::operator_new(size_of::<TestResource>()) as *mut TestResource,
            TestResource::new(two_byte_source),
        );
        let string = MaybeLocal::<String>::to_local_checked(&mut String::new_external_two_byte(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            resource as *mut ExternalStringResource,
        ));
        let i_string = Utils::open_direct_handle_string(Local::<String>::deref(&raw const string));
        rt::scoped!(NativeContextStats, stats = NativeContextStats::new());
        NativeContextStats::increment_size(
            &raw mut stats,
            HeapObject::ptr(
                WithInternalIsolateMixinWithCppHeap::native_context(this as *const WithInternalIsolateMixinWithCppHeap)
                    .arrow()
                    .arrow()
                    .arrow() as *const HeapObject,
            ),
            HeapObject::map(i_string.arrow().arrow().arrow() as *const HeapObject),
            i_string.deref().base,
            10,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"10u + 10u * 2".as_ptr(),
                c"stats.Get(native_context()->ptr())".as_ptr(),
                &(10 + 10 * 2),
                &NativeContextStats::get(
                    &raw const stats,
                    HeapObject::ptr(
                        WithInternalIsolateMixinWithCppHeap::native_context(
                            this as *const WithInternalIsolateMixinWithCppHeap,
                        )
                        .arrow()
                        .arrow()
                        .arrow() as *const HeapObject,
                    ),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_stats_external_string_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NativeContextStatsExternalString".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 203)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 203), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 203), UniquePtrMemoryMeasurementTestNativeContextStatsExternalStringTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryMeasurementTestNativeContextStatsExternalStringTest>, UniquePtrMemoryMeasurementTestNativeContextStatsExternalStringTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextStatsExternalStringTest>::new_memory_measurement_test_native_context_stats_external_string_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementTestNativeContextStatsExternalStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextStatsExternalStringTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsExternalStringTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsExternalStringTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsExternalStringTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsExternalStringTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestNativeContextStatsExternalStringTest),
    pub setup:
        unsafe fn(*mut MemoryMeasurementTestNativeContextStatsExternalStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestNativeContextStatsExternalStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestNativeContextStatsExternalStringTestVtable {
        destroy: MemoryMeasurementTestNativeContextStatsExternalStringTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestNativeContextStatsExternalStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestNativeContextStatsExternalStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<f64, allocator<f64>>, delays = vector::<f64, allocator<f64>>::new());
        for _ in 0..10i32 {
            Isolate::measure_memory(
                WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
                ),
                unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr::<
                    unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                    MockMeasureMemoryDelegate,
                >(
                    &mut rt::scoped(make_unique::<
                        MockMeasureMemoryDelegate,
                        unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                    >(MockMeasureMemoryDelegate::new()))
                    .0,
                ),
                MeasureMemoryExecution::Default,
            );
            vector::<f64, allocator<f64>>::push_back_move(
                &raw mut delays,
                MockPlatform::delay(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin)),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(MockPlatform::pending_task(
                            WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin)
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/memory-measurement-unittest.cc"),
                            220,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"mock_platform().PendingTask()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            MockPlatform::perform_task(WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin));
        }
        sort_wrap_iter::<f64>(
            vector::<f64, allocator<f64>>::begin_mut(&raw mut delays),
            vector::<f64, allocator<f64>>::end_mut(&raw mut delays),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_f64(
                &raw mut gtest_ar,
                c"delays[0]".as_ptr(),
                c"delays.back()".as_ptr(),
                vector::<f64, allocator<f64>>::index_mut(&raw mut delays, 0),
                vector::<f64, allocator<f64>>::back_mut(&raw mut delays),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                        224,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_with_mock_platform_test_randomized_timeout_test_test_info() {
    *MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MemoryMeasurementWithMockPlatformTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RandomizedTimeout".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 215)).0, get_type_id_test_with_platform_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 215), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 215), UniquePtrMemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest>, UniquePtrMemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest>(TestFactoryImpl::<MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest>::new_memory_measurement_with_mock_platform_test_randomized_timeout_test())).0) as *mut TestFactoryBase)
    };
}

impl MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest),
    pub delete: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest),
    pub setup: unsafe fn(
        *mut MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTestVtable {
        destroy: MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

impl MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest {
    pub unsafe fn test_body(this: *mut Self) {
        Isolate::measure_memory(
            WithIsolateMixin::<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>,
            ),
            unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr::<
                unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                MockMeasureMemoryDelegate,
            >(
                &mut rt::scoped(make_unique::<
                    MockMeasureMemoryDelegate,
                    unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                >(MockMeasureMemoryDelegate::new()))
                .0,
            ),
            MeasureMemoryExecution::Lazy,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MockPlatform::pending_task(
                        WithMockPlatformMixin::mock_platform(this as *mut WithMockPlatformMixin)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/memory-measurement-unittest.cc"),
                        230,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"mock_platform().PendingTask()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_with_mock_platform_test_lazy_memory_measurement_test_test_info() {
    *MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(
                c"MemoryMeasurementWithMockPlatformTest".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
            c"LazyMemoryMeasurement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                227,
            ))
            .0,
            get_type_id_test_with_platform_with_mock_platform_mixin(),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 227
            ),
            SuiteApiResolver::<
                WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
            >::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(), 227
            ),
            UniquePtrMemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest>,
                        UniquePtrMemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest,
                    >(TestFactoryImpl::<
                        MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest,
                    >::new_memory_measurement_with_mock_platform_test_lazy_memory_measurement_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_mock_platform_mixin(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest),
    pub delete: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest),
    pub setup: unsafe fn(
        *mut MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTestVtable {
        destroy: MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestPartiallyInitializedJSFunctionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestPartiallyInitializedJSFunctionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        // Use indirect handles across empty_message_queues()'s stackless GC task.
        let js_function = Factory::new_function_for_testing(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ),
            DirectHandle::<crate::src::objects::string::String>::from_handle(
                FactoryBase::<Factory>::new_string_from_ascii_checked(
                    WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                        this as *const WithInternalIsolateMixinWithCppHeap,
                    ) as *mut FactoryBase<Factory>,
                    c"test".as_ptr(),
                    AllocationType::Young,
                ),
            ),
        );
        let context =
            Handle::<contexts::Context>::with_object(JSFunction::context(js_function.arrow().arrow()), isolate);
        // 1. Start simulating deserialization.
        isolate::Isolate::register_deserializer_started(isolate);
        // 2. Set the context field to the uninitialized sentinel.
        <TaggedField<Object, 20>>::store_object::<20>(
            js_function.deref().base,
            TaggedObject::from_tagged_impl(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        Isolate::measure_memory(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr::<
                unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                MockMeasureMemoryDelegate,
            >(
                &mut rt::scoped(make_unique::<
                    MockMeasureMemoryDelegate,
                    unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                >(MockMeasureMemoryDelegate::new()))
                .0,
            ),
            MeasureMemoryExecution::Eager,
        );
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>);
        // 4. Restore the value and complete deserialization.
        <TaggedField<Object, 20>>::store_object::<20>(
            js_function.deref().base,
            TaggedObject::from_tagged_impl(context.deref().base.base),
        );
        isolate::Isolate::register_deserializer_finished(isolate);
    }
}

pub static MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_partially_initialized_js_function_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PartiallyInitializedJSFunction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                233,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                233,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                233,
            ),
            UniquePtrMemoryMeasurementTestPartiallyInitializedJSFunctionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemoryMeasurementTestPartiallyInitializedJSFunctionTest>,
                    UniquePtrMemoryMeasurementTestPartiallyInitializedJSFunctionTest,
                >(TestFactoryImpl::<
                    MemoryMeasurementTestPartiallyInitializedJSFunctionTest,
                >::new_memory_measurement_test_partially_initialized_js_function_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTestPartiallyInitializedJSFunctionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestPartiallyInitializedJSFunctionTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedJSFunctionTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedJSFunctionTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedJSFunctionTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedJSFunctionTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedJSFunctionTest),
    pub setup:
        unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedJSFunctionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestPartiallyInitializedJSFunctionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestPartiallyInitializedJSFunctionTestVtable {
        destroy: MemoryMeasurementTestPartiallyInitializedJSFunctionTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestPartiallyInitializedJSFunctionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestPartiallyInitializedJSFunctionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestPartiallyInitializedContextTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl MemoryMeasurementTestPartiallyInitializedContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        );
        let scope_info =
            DirectHandle::<ScopeInfo>::from_handle(FactoryBase::<Factory>::global_this_binding_scope_info::<
                isolate::Isolate,
            >(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
            ));
        let context = indirect_handle_with_isolate::<contexts::Context>(
            Factory::new_script_context(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ),
                WithInternalIsolateMixinWithCppHeap::native_context(this as *const WithInternalIsolateMixinWithCppHeap),
                scope_info,
            ),
            isolate,
        );
        let map = Handle::<Map>::with_object(HeapObject::map(context.arrow().arrow() as *const HeapObject), isolate);
        let saved_native_context =
            Handle::<NativeContext>::with_object(Map::native_context(map.arrow().arrow()), isolate);
        // 1. Start simulating deserialization.
        isolate::Isolate::register_deserializer_started(isolate);
        // 2. Set the native context field to the uninitialized sentinel.
        <TaggedField<Object, 20>>::store_object::<20>(
            map.deref().base,
            TaggedObject::from_tagged_impl(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        Isolate::measure_memory(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr::<
                unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                MockMeasureMemoryDelegate,
            >(
                &mut rt::scoped(make_unique::<
                    MockMeasureMemoryDelegate,
                    unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                >(MockMeasureMemoryDelegate::new()))
                .0,
            ),
            MeasureMemoryExecution::Eager,
        );
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(this as *mut WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>);
        // 4. Restore the value and complete deserialization.
        <TaggedField<Object, 20>>::store_object::<20>(
            map.deref().base,
            TaggedObject::from_tagged_impl(saved_native_context.deref().base.base),
        );
        isolate::Isolate::register_deserializer_finished(isolate);
    }
}

pub static MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_partially_initialized_context_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MemoryMeasurementTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"PartiallyInitializedContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                256,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/memory-measurement-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrMemoryMeasurementTestPartiallyInitializedContextTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MemoryMeasurementTestPartiallyInitializedContextTest>,
                    UniquePtrMemoryMeasurementTestPartiallyInitializedContextTest,
                >(TestFactoryImpl::<
                    MemoryMeasurementTestPartiallyInitializedContextTest,
                >::new_memory_measurement_test_partially_initialized_context_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MemoryMeasurementTestPartiallyInitializedContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestPartiallyInitializedContextTestVtable {
    pub destroy: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedContextTest),
    pub delete: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedContextTest),
    pub set_up: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedContextTest),
    pub tear_down: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedContextTest),
    pub test_body: unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedContextTest),
    pub setup:
        unsafe fn(*mut MemoryMeasurementTestPartiallyInitializedContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<MemoryMeasurementTestPartiallyInitializedContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MemoryMeasurementTestPartiallyInitializedContextTestVtable {
        destroy: MemoryMeasurementTestPartiallyInitializedContextTest::destroy,
        delete: |p0| unsafe {
            MemoryMeasurementTestPartiallyInitializedContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MemoryMeasurementTestPartiallyInitializedContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
