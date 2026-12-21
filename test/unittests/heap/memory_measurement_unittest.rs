// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/memory-measurement-unittest.cc

use std::ptr;
use crate::include::libplatform::libplatform::{IdleTaskSupport, PriorityMode};
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::New;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, IdleTask, JobHandle, PageAllocator, Platform, ScopedBlockingCall,
    ScopedBoostablePriority, Task, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TracingController,
};
use crate::include::v8_primitive::{ExternalStringResource, ExternalStringResourceBase, SharedMemoryUsageRecorder, String};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_statistics::{MeasureMemoryDelegate, MeasureMemoryDelegateResult, MeasureMemoryExecution};
use crate::lib::algorithm::sort_wrap_iter;
use crate::lib::memory::{
    UniquePtrMemoryMeasurementTestNativeContextInferrerGlobalObjectTest,
    UniquePtrMemoryMeasurementTestNativeContextInferrerJSFunctionTest,
    UniquePtrMemoryMeasurementTestNativeContextInferrerJSObjectTest,
    UniquePtrMemoryMeasurementTestNativeContextStatsArrayBuffersTest,
    UniquePtrMemoryMeasurementTestNativeContextStatsExternalStringTest,
    UniquePtrMemoryMeasurementTestNativeContextStatsMergeTest,
    UniquePtrMemoryMeasurementTestPartiallyInitializedContextTest,
    UniquePtrMemoryMeasurementTestPartiallyInitializedJSFunctionTest,
    UniquePtrMemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest,
    UniquePtrMemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest, allocator, default_delete, eq_unique_ptr,
    make_shared, make_unique, shared_ptr, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check_not_null, unreachable};
use crate::src::common::globals::{AllocationType, PtrComprCageBase};
use crate::src::handles::handles::{DirectHandle, Handle_2, indirect_handle_with_isolate};
use crate::src::heap::memory_measurement::{NativeContextInferrer, NativeContextStats};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::DefaultPlatform;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSGlobalObject;
use crate::src::objects::objects::Object;
use crate::src::objects::scope_info::ScopeInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::tagged_field::TaggedField;
use crate::src::utils::allocation::delete_array;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_183_VALUE, SOURCE_LOCATION_IMPL_271_VALUE,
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
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_2, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestResource {
    pub base: ExternalStringResource,
    pub data: Ptr<u16>,
    pub length: usize,
}

rt::derives!(TestResource, base: ExternalStringResource);

impl TestResource {
    #[inline]
    pub unsafe fn new(data: Ptr<u16>) -> Self {
        let mut this = Self { base: ExternalStringResource::new(), data, length: 0 };
        this.vptr = Ptr::new(rt::table!(TEST_RESOURCE_VTABLE));
        while *data.add(this.length) != 0 {
            this.length = this.length.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_RESOURCE_VTABLE));
        delete_array(self.data);
        ExternalStringResource::destroy(self);
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u16> { self.data }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.length }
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
    type_info: ptr::null(),
    slots: TestResourceVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_cacheable: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).is_cacheable() },
        unaccount: |p0, p1| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unaccount(Ptr::new(p1)) },
        estimate_memory_usage: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_memory_usage() },
        estimate_shared_memory_usage: |p0, p1| unsafe {
            Ptr::new(p0 as *mut ExternalStringResourceBase).estimate_shared_memory_usage(Ptr::new(p1))
        },
        dispose: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).dispose() },
        lock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).lock() },
        unlock: |p0| unsafe { Ptr::new(p0 as *mut ExternalStringResourceBase).unlock() },
        data: |p0| unsafe { (*p0).data().raw() as *const u16 },
        length: |p0| unsafe { (*p0).length() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockMeasureMemoryDelegate {
    pub base: MeasureMemoryDelegate,
}

rt::derives!(MockMeasureMemoryDelegate, base: MeasureMemoryDelegate);

impl MockMeasureMemoryDelegate {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MeasureMemoryDelegate::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_MEASURE_MEMORY_DELEGATE_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockMeasureMemoryDelegateVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MeasureMemoryDelegate::destroy(self); }

    #[inline]
    pub unsafe fn should_measure(&self, context: Local<Context>) -> bool { true }

    #[inline]
    pub unsafe fn measurement_complete(&self, result: MeasureMemoryDelegateResult) {}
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
        type_info: ptr::null(),
        slots: MockMeasureMemoryDelegateVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            should_measure: |p0, p1| unsafe { (*p0).should_measure(rt::same_bytes(p1)) },
            measurement_complete: |p0, p1| unsafe { (*p0).measurement_complete(p1) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay: f64,
    pub task: unique_ptr<Task, default_delete<Task>>,
}

rt::derives!(MockTaskRunner, base: TaskRunner);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay: -1.0, task: unique_ptr::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<MockTaskRunnerVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TASK_RUNNER_VTABLE));
        self.task.destroy::<(), (), (), ()>();
        TaskRunner::destroy(self);
    }
}

rt::forward!(MockTaskRunner as New: new() -> Self = Self::new);

impl MockTaskRunner {
    #[inline]
    pub unsafe fn post_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.task.assign_move::<(), (), ()>(task.p());
    }

    #[inline]
    pub unsafe fn post_non_nestable_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_271_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.m().delay = delay_in_seconds;
        self.post_task(
            unique_ptr::new_move(task.p()),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_183_VALUE.p() }),
        );
    }

    #[inline]
    pub unsafe fn post_non_nestable_delayed_task_impl(
        &self,
        mut task: unique_ptr<Task, default_delete<Task>>,
        delay_in_seconds: f64,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        self.post_delayed_task_impl(unique_ptr::new_move(task.p()), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn post_idle_task_impl(
        &self,
        mut task: unique_ptr<IdleTask, default_delete<IdleTask>>,
        location: Ptr<SourceLocation>,
    ) {
        let _task = rt::guard(task.p());
        unreachable!()
    }

    #[inline]
    pub unsafe fn idle_tasks_enabled(&self) -> bool { false }

    #[inline]
    pub unsafe fn non_nestable_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn non_nestable_delayed_tasks_enabled(&self) -> bool { true }

    #[inline]
    pub unsafe fn pending_task(&self) -> bool { !eq_unique_ptr(self.task, Ptr::null()) }

    #[inline]
    pub unsafe fn delay(&self) -> f64 { self.delay }

    #[inline]
    pub unsafe fn perform_task(&self) {
        rt::scoped!(unique_ptr<Task, default_delete<Task>>, task = unique_ptr::new_move(self.task.p()));
        task.run();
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
    pub base: DefaultPlatform,
    pub default_platform: Ptr<Platform>,
    pub task_runner: shared_ptr<MockTaskRunner>,
}

rt::derives!(MockPlatform, base: DefaultPlatform);

impl MockPlatform {
    #[inline]
    pub unsafe fn construct(&self, default_platform: Ptr<Platform>) {
        DefaultPlatform::construct(self, 0, IdleTaskSupport::Disabled, unique_ptr::new(), PriorityMode::DontApply);
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        self.m().default_platform = default_platform;
        self.m().task_runner = make_shared::<MockTaskRunner>();
        check_not_null!(self.default_platform, c"(default_platform_) != nullptr");
        self.ensure_background_task_runner_initialized();
        V8::set_platform_for_testing(self.p().cast());
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_PLATFORM_VTABLE));
        if V8::get_current_platform() == self.p().cast() {
            V8::set_platform_for_testing(self.default_platform);
        }
        self.task_runner.destroy();
        DefaultPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn get_foreground_task_runner(&self, p1: Ptr<Isolate>, p2: TaskPriority) -> shared_ptr<TaskRunner> {
        shared_ptr::from_shared_ptr_copy(self.task_runner)
    }

    #[inline]
    pub unsafe fn pending_task(&self) -> bool { self.task_runner.pending_task() }

    #[inline]
    pub unsafe fn perform_task(&self) { self.task_runner.perform_task(); }

    #[inline]
    pub unsafe fn delay(&self) -> f64 { self.task_runner.delay() }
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
    type_info: ptr::null(),
    slots: MockPlatformVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_page_allocator();
            p_.raw()
        },
        get_thread_isolated_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_thread_isolated_allocator();
            p_.raw()
        },
        get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).get_zero_segment_size() },
        on_critical_memory_pressure: |p0| unsafe { Ptr::new(p0 as *mut Platform).on_critical_memory_pressure() },
        number_of_worker_threads: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).number_of_worker_threads() },
        get_foreground_task_runner: |p0, p1, p2| unsafe {
            (*p0).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
        },
        idle_tasks_enabled: |p0, p1| unsafe { Ptr::new(p0 as *mut DefaultPlatform).idle_tasks_enabled(Ptr::new(p1)) },
        create_boostable_priority_scope: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
        },
        create_blocking_scope: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
        },
        monotonically_increasing_time: |p0| unsafe {
            Ptr::new(p0 as *mut DefaultPlatform).monotonically_increasing_time()
        },
        current_clock_time_milliseconds: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
        },
        current_clock_time_millis: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).current_clock_time_millis() },
        current_clock_time_milliseconds_high_resolution: |p0| unsafe {
            Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
        },
        get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut DefaultPlatform).get_stack_trace_printer() },
        get_tracing_controller: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut DefaultPlatform).get_tracing_controller();
            p_.raw()
        },
        dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
        get_high_allocation_throughput_observer: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
            p_.raw()
        },
        create_job_impl: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DefaultPlatform).create_job_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut DefaultPlatform).post_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                Ptr::new(p3),
            )
        },
        post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut DefaultPlatform).post_delayed_task_on_worker_thread_impl(
                TaskPriority::from_raw(p1),
                rt::same_bytes(p2),
                p3,
                Ptr::new(p4),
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

rt::derives!(WithMockPlatformMixin, base: TestWithPlatform);

impl WithMockPlatformMixin {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.mock_platform.destroy();
        TestWithPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_MOCK_PLATFORM_MIXIN_VTABLE));
        self.mock_platform.construct(self.platform());
    }

    #[inline]
    pub unsafe fn mock_platform(&self) -> Ptr<MockPlatform> { self.mock_platform.p() }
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
        type_info: ptr::null(),
        slots: WithMockPlatformMixinVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryMeasurementTestNativeContextInferrerGlobalObjectTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestNativeContextInferrerGlobalObjectTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestNativeContextInferrerGlobalObjectTest {
    pub unsafe fn test_body(&self) {
        let global =
            <DirectHandle<JSGlobalObject>>::with_object(
                WithInternalIsolateMixinWithCppHeap::native_context(self).global_object(),
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            );
        let inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        expect_true!(
            inferrer.infer(
                PtrComprCageBase::from_isolate(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)),
                global.map(),
                global.deref().base,
                inferred_context.p()
            ),
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            c"inferrer.Infer(i_isolate(), global->map(), *global, &inferred_context)",
            160
        );
        expect_eq_2!(
            Ptr::to(&mut WithInternalIsolateMixinWithCppHeap::native_context(self).ptr()),
            inferred_context.p(),
            usize,
            usize,
            c"native_context()->ptr()",
            c"inferred_context",
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            161
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextInferrerGlobalObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 154)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 154), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 154), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestNativeContextInferrerGlobalObjectTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextInferrerGlobalObjectTest>::new_memory_measurement_test_native_context_inferrer_global_object_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestNativeContextInferrerGlobalObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_GLOBAL_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestNativeContextInferrerGlobalObjectTestVtable {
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
pub struct MemoryMeasurementTestNativeContextInferrerJSFunctionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestNativeContextInferrerJSFunctionTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestNativeContextInferrerJSFunctionTest {
    pub unsafe fn test_body(&self) {
        let function = <DirectHandle<HeapObject>>::from_handle(WithInternalIsolateMixinWithCppHeap::run_js(
            self,
            c"(function () { return 1; })".p(),
        ));
        let inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        expect_true!(
            inferrer.infer(
                PtrComprCageBase::from_isolate(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)),
                function.map(),
                function.deref_heap_object(),
                inferred_context.p()
            ),
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            c"inferrer.Infer(i_isolate(), function->map(), *function, &inferred_context)",
            170
        );
        expect_eq_2!(
            Ptr::to(&mut WithInternalIsolateMixinWithCppHeap::native_context(self).ptr()),
            inferred_context.p(),
            usize,
            usize,
            c"native_context()->ptr()",
            c"inferred_context",
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            171
        );
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_inferrer_js_function_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextInferrerJSFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 164), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestNativeContextInferrerJSFunctionTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextInferrerJSFunctionTest>::new_memory_measurement_test_native_context_inferrer_js_function_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestNativeContextInferrerJSFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestNativeContextInferrerJSFunctionTestVtable {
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
pub struct MemoryMeasurementTestNativeContextInferrerJSObjectTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestNativeContextInferrerJSObjectTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestNativeContextInferrerJSObjectTest {
    pub unsafe fn test_body(&self) {
        let object = <DirectHandle<HeapObject>>::from_handle(WithInternalIsolateMixinWithCppHeap::run_js(
            self,
            c"({a : 10})".p(),
        ));
        let inferrer = rt::room!(NativeContextInferrer);
        let mut inferred_context: usize = 0;
        expect_true!(
            inferrer.infer(
                PtrComprCageBase::from_isolate(WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self)),
                object.map(),
                object.deref_heap_object(),
                inferred_context.p()
            ),
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            c"inferrer.Infer(i_isolate(), object->map(), *object, &inferred_context)",
            179
        );
        expect_eq_2!(
            Ptr::to(&mut WithInternalIsolateMixinWithCppHeap::native_context(self).ptr()),
            inferred_context.p(),
            usize,
            usize,
            c"native_context()->ptr()",
            c"inferred_context",
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            180
        );
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_inferrer_js_object_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextInferrerJSObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 174)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 174), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 174), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestNativeContextInferrerJSObjectTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextInferrerJSObjectTest>::new_memory_measurement_test_native_context_inferrer_js_object_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestNativeContextInferrerJSObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_INFERRER_JS_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestNativeContextInferrerJSObjectTestVtable {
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
pub struct MemoryMeasurementTestNativeContextStatsMergeTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestNativeContextStatsMergeTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestNativeContextStatsMergeTest {
    pub unsafe fn test_body(&self) {
        let object = <DirectHandle<HeapObject>>::from_handle(WithInternalIsolateMixinWithCppHeap::run_js(
            self,
            c"({a : 10})".p(),
        ));
        rt::scoped!(NativeContextStats, stats1 = NativeContextStats::new());
        rt::scoped!(NativeContextStats, stats2 = NativeContextStats::new());
        stats1.increment_size(
            WithInternalIsolateMixinWithCppHeap::native_context(self).ptr(),
            object.map(),
            object.deref_heap_object(),
            10,
        );
        stats2.increment_size(
            WithInternalIsolateMixinWithCppHeap::native_context(self).ptr(),
            object.map(),
            object.deref_heap_object(),
            20,
        );
        stats1.merge(stats2.p());
        expect_eq_2!(
            Ptr::to(&mut 30),
            Ptr::to(&mut stats1.get(WithInternalIsolateMixinWithCppHeap::native_context(self).ptr())),
            u32,
            usize,
            c"30u",
            c"stats1.Get(native_context()->ptr())",
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            189
        );
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_stats_merge_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextStatsMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 183), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestNativeContextStatsMergeTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextStatsMergeTest>::new_memory_measurement_test_native_context_stats_merge_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestNativeContextStatsMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestNativeContextStatsMergeTestVtable {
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
pub struct MemoryMeasurementTestNativeContextStatsArrayBuffersTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestNativeContextStatsArrayBuffersTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestNativeContextStatsArrayBuffersTest {
    pub unsafe fn test_body(&self) {
        let array_buffer = ArrayBuffer::make_usize(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            1000,
            BackingStoreInitializationMode::ZeroInitialized,
        );
        let i_array_buffer = Utils::open_direct_handle_array_buffer(array_buffer.deref());
        rt::scoped!(NativeContextStats, stats = NativeContextStats::new());
        stats.increment_size(
            WithInternalIsolateMixinWithCppHeap::native_context(self).ptr(),
            i_array_buffer.map(),
            i_array_buffer.deref().base,
            10,
        );
        expect_eq_2!(
            Ptr::to(&mut 1010),
            Ptr::to(&mut stats.get(WithInternalIsolateMixinWithCppHeap::native_context(self).ptr())),
            u32,
            usize,
            c"1010u",
            c"stats.Get(native_context()->ptr())",
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            200
        );
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_stats_array_buffers_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextStatsArrayBuffers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 192)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 192), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 192), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestNativeContextStatsArrayBuffersTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextStatsArrayBuffersTest>::new_memory_measurement_test_native_context_stats_array_buffers_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestNativeContextStatsArrayBuffersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_ARRAY_BUFFERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestNativeContextStatsArrayBuffersTestVtable {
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
pub struct MemoryMeasurementTestNativeContextStatsExternalStringTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestNativeContextStatsExternalStringTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestNativeContextStatsExternalStringTest {
    pub unsafe fn test_body(&self) {
        let c_source = c"0123456789".p();
        let two_byte_source = ascii_to_two_byte_string(c_source);
        let resource = rt::new_at(
            rt::operator_new(size_of::<TestResource>()).cast::<TestResource>(),
            TestResource::new(two_byte_source),
        );
        let string = Ptr::to(&mut String::new_external_two_byte(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            resource.cast(),
        ))
        .to_local_checked();
        let i_string = Utils::open_direct_handle_string(string.deref());
        rt::scoped!(NativeContextStats, stats = NativeContextStats::new());
        stats.increment_size(
            WithInternalIsolateMixinWithCppHeap::native_context(self).ptr(),
            i_string.map(),
            i_string.deref().base,
            10,
        );
        expect_eq_2!(
            Ptr::to(&mut (10 + 10 * 2)),
            Ptr::to(&mut stats.get(WithInternalIsolateMixinWithCppHeap::native_context(self).ptr())),
            u32,
            usize,
            c"10u + 10u * 2",
            c"stats.Get(native_context()->ptr())",
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            212
        );
    }
}

pub static MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_native_context_stats_external_string_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"NativeContextStatsExternalString".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 203)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 203), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 203), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestNativeContextStatsExternalStringTest>(TestFactoryImpl::<MemoryMeasurementTestNativeContextStatsExternalStringTest>::new_memory_measurement_test_native_context_stats_external_string_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestNativeContextStatsExternalStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_NATIVE_CONTEXT_STATS_EXTERNAL_STRING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestNativeContextStatsExternalStringTestVtable {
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
pub struct MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<f64, allocator<f64>>, delays = vector::<f64, allocator<f64>>::new());
        for _ in 0..10i32 {
            self.v8_isolate().measure_memory(
                unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                    >(MockMeasureMemoryDelegate::new()))
                    .0,
                )),
                MeasureMemoryExecution::Default,
            );
            delays.push_back_move(self.mock_platform().delay());
            assert_true!(
                self.mock_platform().pending_task(),
                c"../../test/unittests/heap/memory-measurement-unittest.cc",
                c"mock_platform().PendingTask()",
                220
            );
            self.mock_platform().perform_task();
        }
        sort_wrap_iter(delays.begin_mut(), delays.end_mut());
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_f64(c"delays[0]".p(), c"delays.back()".p(), delays.index_mut(0), delays.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/memory-measurement-unittest.cc".p(),
                    224,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_with_mock_platform_test_randomized_timeout_test_test_info() {
    *MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementWithMockPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomizedTimeout".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 215)).0), get_type_id_test_with_platform_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 215), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 215), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest>(TestFactoryImpl::<MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest>::new_memory_measurement_with_mock_platform_test_randomized_timeout_test())).0).release().cast())
    };
}

impl MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_RANDOMIZED_TIMEOUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: MemoryMeasurementWithMockPlatformTestRandomizedTimeoutTestVtable {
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
pub struct MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest {
    pub base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>,
}

rt::derives!(MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest, base: WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>);

impl MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest {
    pub unsafe fn test_body(&self) {
        self.v8_isolate().measure_memory(
            unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<
                    _,
                    unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                >(MockMeasureMemoryDelegate::new()))
                .0,
            )),
            MeasureMemoryExecution::Lazy,
        );
        expect_false_2!(
            self.mock_platform().pending_task(),
            c"../../test/unittests/heap/memory-measurement-unittest.cc",
            c"mock_platform().PendingTask()",
            230
        );
    }
}

pub static MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_with_mock_platform_test_lazy_memory_measurement_test_test_info() {
    *MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementWithMockPlatformTest".p(), rt::zeroed!(allocator<i8>))).0), c"LazyMemoryMeasurement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 227)).0), get_type_id_test_with_platform_with_mock_platform_mixin(), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 227), SuiteApiResolver::<WithIsolateScopeMixin<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 227), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest>(TestFactoryImpl::<MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest>::new_memory_measurement_with_mock_platform_test_lazy_memory_measurement_test())).0).release().cast())
    };
}

impl MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::construct_test_with_platform_with_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_WITH_MOCK_PLATFORM_TEST_LAZY_MEMORY_MEASUREMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        WithIsolateScopeMixin::<WithIsolateMixin<WithMockPlatformMixin, { CountersMode::NoCounters as u32 }>>::destroy_test_with_platform_with_mock_platform_mixin(self);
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
    type_info: ptr::null(),
    slots: MemoryMeasurementWithMockPlatformTestLazyMemoryMeasurementTestVtable {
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
pub struct MemoryMeasurementTestPartiallyInitializedJSFunctionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestPartiallyInitializedJSFunctionTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestPartiallyInitializedJSFunctionTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        // Use indirect handles across empty_message_queues()'s stackless GC task.
        let js_function = WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
            .new_function_for_testing(DirectHandle::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                    .new_string_from_ascii_checked(c"test".p(), AllocationType::Young),
            ));
        let context = Handle_2::with_object(js_function.context(), isolate);
        // 1. Start simulating deserialization.
        isolate.register_deserializer_started();
        // 2. Set the context field to the uninitialized sentinel.
        <TaggedField<Object, 20>>::store_object::<20>(
            js_function.deref().base,
            TaggedObject::from_tagged_impl(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .measure_memory(
                unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                    >(MockMeasureMemoryDelegate::new()))
                    .0,
                )),
                MeasureMemoryExecution::Eager,
            );
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(self);
        // 4. Restore the value and complete deserialization.
        <TaggedField<Object, 20>>::store_object::<20>(
            js_function.deref().base,
            TaggedObject::from_tagged_impl(context.deref().base.base),
        );
        isolate.register_deserializer_finished();
    }
}

pub static MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_partially_initialized_js_function_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"PartiallyInitializedJSFunction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 233)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 233), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 233), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestPartiallyInitializedJSFunctionTest>(TestFactoryImpl::<MemoryMeasurementTestPartiallyInitializedJSFunctionTest>::new_memory_measurement_test_partially_initialized_js_function_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestPartiallyInitializedJSFunctionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_JS_FUNCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestPartiallyInitializedJSFunctionTestVtable {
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
pub struct MemoryMeasurementTestPartiallyInitializedContextTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(MemoryMeasurementTestPartiallyInitializedContextTest, base: TestWithHeapInternalsAndContext);

impl MemoryMeasurementTestPartiallyInitializedContextTest {
    pub unsafe fn test_body(&self) {
        let isolate = WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self);
        let scope_info = <DirectHandle<ScopeInfo>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).global_this_binding_scope_info(),
        );
        let context = indirect_handle_with_isolate(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self)
                .new_script_context(WithInternalIsolateMixinWithCppHeap::native_context(self), scope_info),
            isolate,
        );
        let map = Handle_2::with_object(context.map(), isolate);
        let saved_native_context = Handle_2::with_object(map.native_context(), isolate);
        // 1. Start simulating deserialization.
        isolate.register_deserializer_started();
        // 2. Set the native context field to the uninitialized sentinel.
        <TaggedField<Object, 20>>::store_object::<20>(
            map.deref().base,
            TaggedObject::from_tagged_impl(Smi::uninitialized_deserialization_value().base),
        );
        // 3. Request memory measurement and run all tasks. GC that runs as part
        // of the measurement should not crash.
        WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)
            .measure_memory(
                unique_ptr::<MeasureMemoryDelegate, default_delete<MeasureMemoryDelegate>>::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique::<
                        _,
                        unique_ptr<MockMeasureMemoryDelegate, default_delete<MockMeasureMemoryDelegate>>,
                    >(MockMeasureMemoryDelegate::new()))
                    .0,
                )),
                MeasureMemoryExecution::Eager,
            );
        WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::empty_message_queues(self);
        // 4. Restore the value and complete deserialization.
        <TaggedField<Object, 20>>::store_object::<20>(
            map.deref().base,
            TaggedObject::from_tagged_impl(saved_native_context.deref().base.base),
        );
        isolate.register_deserializer_finished();
    }
}

pub static MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_memory_measurement_test_partially_initialized_context_test_test_info() {
    *MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MemoryMeasurementTest".p(), rt::zeroed!(allocator<i8>))).0), c"PartiallyInitializedContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 256), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/memory-measurement-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMemoryMeasurementTestPartiallyInitializedContextTest>(TestFactoryImpl::<MemoryMeasurementTestPartiallyInitializedContextTest>::new_memory_measurement_test_partially_initialized_context_test())).0).release().cast())
    };
}

impl MemoryMeasurementTestPartiallyInitializedContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MEMORY_MEASUREMENT_TEST_PARTIALLY_INITIALIZED_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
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
    type_info: ptr::null(),
    slots: MemoryMeasurementTestPartiallyInitializedContextTestVtable {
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
