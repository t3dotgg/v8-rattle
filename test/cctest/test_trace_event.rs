// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-trace-event.cc

use crate::imports::strncmp;
use crate::include::v8_primitive;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::{Destroy, Maybe};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_platform::{
    BlockingType, ConvertableToTraceFormat, HighAllocationThroughputObserver, JobHandle, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TraceStateObserver,
    TracingController,
};
use crate::include::v8_primitive::{Boolean, Integer, Primitive, Symbol};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ConstructorBehavior, ObjectTemplate};
use crate::include::v8_value::Value;
use crate::lib::memory::{Delete, allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::VectorMockTraceObject;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_3, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::copies::base::logging::{cmp_eq_impl_i8, cmp_eq_impl_isize_3};
use crate::src::init::v8::V8;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, TraceID, add_trace_event, add_trace_event_with_arg1_name,
    add_trace_event_with_timestamp,
};
use crate::test_::cctest::cctest::{CcTest, LocalContext, TestPlatform, v8_str};
use crate::test_::cctest::copies::lib::memory::make_unique_i8;
use crate::test_::cctest::copies::src::tracing::trace_event;
use crate::test_::cctest::copies::src::tracing::trace_event::{
    add_trace_event_arg1_val_i32, add_trace_event_arg1_val_i8, add_trace_event_with_timestamp_with_arg2_name,
};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_str;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceObject {
    pub phase: i8,
    pub name: string,
    pub id: usize,
    pub bind_id: usize,
    pub num_args: i32,
    pub flags: u32,
    pub timestamp: isize,
}

impl MockTraceObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).name); }
}

rt::forward!(MockTraceObject as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl MockTraceObject {
    #[inline]
    pub unsafe fn new(
        phase: i8,
        name: *mut string,
        id: usize,
        bind_id: usize,
        num_args: i32,
        flags: i32,
        timestamp: isize,
    ) -> Self {
        Self { phase, name: string::new_copy(name), id, bind_id, num_args, flags: flags as u32, timestamp }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingController {
    pub base: TracingController,
    pub trace_objects: VectorMockTraceObject,
}

impl MockTracingController {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(MOCK_TRACING_CONTROLLER_VTABLE);
        VectorMockTraceObject::destroy_5(&raw mut (*this).trace_objects);
        TracingController::destroy(this as *mut TracingController);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TracingController::new(), trace_objects: VectorMockTraceObject::new() };
        this.base.vptr = rt::table!(MOCK_TRACING_CONTROLLER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn add_trace_event(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
    ) -> usize {
        Self::add_trace_event_with_timestamp(
            this,
            phase,
            category_enabled_flag,
            name,
            scope,
            id,
            bind_id,
            num_args,
            arg_names,
            arg_types,
            arg_values,
            arg_convertables,
            flags,
            0,
        )
    }

    #[inline]
    pub unsafe fn add_trace_event_with_timestamp(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        mut id: usize,
        mut bind_id: usize,
        mut num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        mut flags: u32,
        mut timestamp: isize,
    ) -> usize {
        rt::scoped!(unique_ptr<MockTraceObject, default_delete<MockTraceObject>>, to = {
            rt::temp!(t, string);
            *t.p() = string::with_s(name, rt::zeroed!(allocator<i8>));
            let a = t.live();
            make_unique_i8(phase, a, &raw mut id, &raw mut bind_id, &raw mut num_args, &raw mut flags, &raw mut timestamp)
        });
        VectorMockTraceObject::push_back(&raw mut (*this).trace_objects, &raw mut to);
        0
    }

    #[inline]
    pub unsafe fn update_trace_event_duration(
        this: *mut Self,
        category_enabled_flag: *const u8,
        name: *const i8,
        handle: usize,
    ) {
    }

    #[inline]
    pub unsafe fn get_category_group_enabled(this: *mut Self, name: *const i8) -> *const u8 {
        if strncmp(name, c"v8-cat".as_ptr(), 6) != 0 {
            GET_CATEGORY_GROUP_ENABLED_NO.p()
        } else {
            GET_CATEGORY_GROUP_ENABLED_YES.p()
        }
    }
}

pub static GET_CATEGORY_GROUP_ENABLED_NO: rt::Global<u8> = rt::Global::new(0);

pub static GET_CATEGORY_GROUP_ENABLED_YES: rt::Global<u8> = rt::Global::new(7);

impl MockTracingController {
    #[inline]
    pub unsafe fn get_mock_trace_objects(this: *const Self) -> *const VectorMockTraceObject {
        &raw const (*this).trace_objects
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingControllerVtable {
    pub destroy: unsafe fn(*mut MockTracingController),
    pub delete: unsafe fn(*mut MockTracingController),
    pub get_category_group_enabled: unsafe fn(*mut MockTracingController, *const i8) -> *const u8,
    pub add_trace_event: unsafe fn(
        *mut MockTracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut *const i8,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
    ) -> usize,
    pub add_trace_event_with_timestamp: unsafe fn(
        *mut MockTracingController,
        i8,
        *const u8,
        *const i8,
        *const i8,
        usize,
        usize,
        i32,
        *mut *const i8,
        *const u8,
        *const usize,
        *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        u32,
        isize,
    ) -> usize,
    pub update_trace_event_duration: unsafe fn(*mut MockTracingController, *const u8, *const i8, usize),
    pub add_trace_state_observer: unsafe fn(*mut MockTracingController, *mut TraceStateObserver),
    pub remove_trace_state_observer: unsafe fn(*mut MockTracingController, *mut TraceStateObserver),
}

pub static MOCK_TRACING_CONTROLLER_VTABLE: rt::Const<(rt::VTable<MockTracingControllerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockTracingControllerVtable {
            destroy: MockTracingController::destroy,
            delete: |p0| unsafe {
                MockTracingController::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_category_group_enabled: MockTracingController::get_category_group_enabled,
            add_trace_event: MockTracingController::add_trace_event,
            add_trace_event_with_timestamp: MockTracingController::add_trace_event_with_timestamp,
            update_trace_event_duration: MockTracingController::update_trace_event_duration,
            add_trace_state_observer: |p0, p1| unsafe {
                TracingController::add_trace_state_observer(p0 as *mut TracingController, p1)
            },
            remove_trace_state_observer: |p0, p1| unsafe {
                TracingController::remove_trace_state_observer(p0 as *mut TracingController, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingPlatform {
    pub base: TestPlatform,
    pub tracing_controller: MockTracingController,
}

impl MockTracingPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestPlatform::new(), tracing_controller: MockTracingController::new() };
        this.base.base.vptr = rt::table!(MOCK_TRACING_PLATFORM_VTABLE);
        this
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MockTracingPlatformVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MOCK_TRACING_PLATFORM_VTABLE);
        MockTracingController::destroy(&raw mut (*this).tracing_controller);
        TestPlatform::destroy(this as *mut TestPlatform);
    }
}

rt::forward!(MockTracingPlatform as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl MockTracingPlatform {
    #[inline]
    pub unsafe fn get_tracing_controller(this: *mut Self) -> *mut TracingController {
        &raw mut (*this).tracing_controller as *mut TracingController
    }

    #[inline]
    pub unsafe fn number_of_trace_objects(this: *mut Self) -> usize {
        VectorMockTraceObject::size(MockTracingController::get_mock_trace_objects(
            &raw const (*this).tracing_controller,
        ))
    }

    #[inline]
    pub unsafe fn get_trace_object(this: *mut Self, index: usize) -> *mut MockTraceObject {
        (*VectorMockTraceObject::at(
            MockTracingController::get_mock_trace_objects(&raw const (*this).tracing_controller),
            index,
        ))
        .get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingPlatformVtable {
    pub destroy: unsafe fn(*mut MockTracingPlatform),
    pub delete: unsafe fn(*mut MockTracingPlatform),
    pub get_page_allocator: unsafe fn(*mut MockTracingPlatform) -> *mut PageAllocator,
    pub get_thread_isolated_allocator: unsafe fn(*mut MockTracingPlatform) -> *mut ThreadIsolatedAllocator,
    pub get_zero_segment_size: unsafe fn(*mut MockTracingPlatform) -> usize,
    pub on_critical_memory_pressure: unsafe fn(*mut MockTracingPlatform),
    pub number_of_worker_threads: unsafe fn(*mut MockTracingPlatform) -> i32,
    pub get_foreground_task_runner: unsafe fn(*mut MockTracingPlatform, *mut Isolate, u8) -> shared_ptr<TaskRunner>,
    pub idle_tasks_enabled: unsafe fn(*mut MockTracingPlatform, *mut Isolate) -> bool,
    pub create_boostable_priority_scope:
        unsafe fn(
            *mut MockTracingPlatform,
        ) -> unique_ptr<ScopedBoostablePriority, default_delete<ScopedBoostablePriority>>,
    pub create_blocking_scope:
        unsafe fn(*mut MockTracingPlatform, i32) -> unique_ptr<ScopedBlockingCall, default_delete<ScopedBlockingCall>>,
    pub monotonically_increasing_time: unsafe fn(*mut MockTracingPlatform) -> f64,
    pub current_clock_time_milliseconds: unsafe fn(*mut MockTracingPlatform) -> isize,
    pub current_clock_time_millis: unsafe fn(*mut MockTracingPlatform) -> f64,
    pub current_clock_time_milliseconds_high_resolution: unsafe fn(*mut MockTracingPlatform) -> f64,
    pub get_stack_trace_printer: unsafe fn(*mut MockTracingPlatform) -> Option<unsafe fn()>,
    pub get_tracing_controller: unsafe fn(*mut MockTracingPlatform) -> *mut TracingController,
    pub dump_without_crashing: unsafe fn(*mut MockTracingPlatform),
    pub get_high_allocation_throughput_observer:
        unsafe fn(*mut MockTracingPlatform) -> *mut HighAllocationThroughputObserver,
    pub create_job_impl: unsafe fn(
        *mut MockTracingPlatform,
        u8,
        usize,
        *const SourceLocation,
    ) -> unique_ptr<JobHandle, default_delete<JobHandle>>,
    pub post_task_on_worker_thread_impl: unsafe fn(*mut MockTracingPlatform, u8, usize, *const SourceLocation),
    pub post_delayed_task_on_worker_thread_impl:
        unsafe fn(*mut MockTracingPlatform, u8, usize, f64, *const SourceLocation),
}

pub static MOCK_TRACING_PLATFORM_VTABLE: rt::Const<(rt::VTable<MockTracingPlatformVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockTracingPlatformVtable {
            destroy: MockTracingPlatform::destroy,
            delete: |p0| unsafe {
                MockTracingPlatform::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_page_allocator: |p0| unsafe { TestPlatform::get_page_allocator(p0 as *mut TestPlatform) },
            get_thread_isolated_allocator: |p0| unsafe {
                TestPlatform::get_thread_isolated_allocator(p0 as *mut TestPlatform)
            },
            get_zero_segment_size: |p0| unsafe { Platform::get_zero_segment_size(p0 as *mut Platform) },
            on_critical_memory_pressure: |p0| unsafe {
                TestPlatform::on_critical_memory_pressure(p0 as *mut TestPlatform)
            },
            number_of_worker_threads: |p0| unsafe { TestPlatform::number_of_worker_threads(p0 as *mut TestPlatform) },
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                TestPlatform::get_foreground_task_runner(p0 as *mut TestPlatform, p1, TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: |p0, p1| unsafe { TestPlatform::idle_tasks_enabled(p0 as *mut TestPlatform, p1) },
            create_boostable_priority_scope: |p0| unsafe {
                Platform::create_boostable_priority_scope(p0 as *mut Platform)
            },
            create_blocking_scope: |p0, p1| unsafe {
                Platform::create_blocking_scope(p0 as *mut Platform, BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: |p0| unsafe {
                TestPlatform::monotonically_increasing_time(p0 as *mut TestPlatform)
            },
            current_clock_time_milliseconds: |p0| unsafe {
                Platform::current_clock_time_milliseconds(p0 as *mut Platform)
            },
            current_clock_time_millis: |p0| unsafe { TestPlatform::current_clock_time_millis(p0 as *mut TestPlatform) },
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Platform::current_clock_time_milliseconds_high_resolution(p0 as *mut Platform)
            },
            get_stack_trace_printer: |p0| unsafe { Platform::get_stack_trace_printer(p0 as *mut Platform) },
            get_tracing_controller: MockTracingPlatform::get_tracing_controller,
            dump_without_crashing: |p0| unsafe { Platform::dump_without_crashing(p0 as *mut Platform) },
            get_high_allocation_throughput_observer: |p0| unsafe {
                Platform::get_high_allocation_throughput_observer(p0 as *mut Platform)
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                TestPlatform::create_job_impl(
                    p0 as *mut TestPlatform,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                TestPlatform::post_task_on_worker_thread_impl(
                    p0 as *mut TestPlatform,
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    p3,
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                TestPlatform::post_delayed_task_on_worker_thread_impl(
                    p0 as *mut TestPlatform,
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
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_trace_event_disabled_category(platform: *mut MockTracingPlatform) {
    // Disabled category, will not add events.
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC110.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC110.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(
            b'B' as i8,
            trace_event_unique_category_group_enabled,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC111.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC111.p(),
            trace_event_unique_category_group_enabled_2 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
        );
    }
    let _cmp = cmp_eq_impl_i32_usize(0, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"0 == platform.NumberOfTraceObjects()");
}

pub unsafe fn test_without_platform_trace_event_disabled_category() {
    test_trace_event_disabled_category(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TRACE_EVENT_DISABLED_CATEGORY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_disabled_category() {
    CcTest::construct(
        REGISTER_TEST_TRACE_EVENT_DISABLED_CATEGORY.p(),
        Some(test_without_platform_trace_event_disabled_category),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventDisabledCategory".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure::to_fn(&Closure { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TRACE_EVENT_DISABLED_CATEGORY.p());
}

/// Disabled category, will not add events.
pub static TRACE_EVENT_UNIQUE_ATOMIC110: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC111: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_2 {
    pub _empty: u8,
}

impl Closure_2 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_trace_event_no_args(platform: *mut MockTracingPlatform) {
    // Enabled category will add 2 events.
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC117.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC117.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(
            b'B' as i8,
            trace_event_unique_category_group_enabled,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC118.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC118.p(),
            trace_event_unique_category_group_enabled_2 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
        );
    }
    let _cmp = cmp_eq_impl_i32_usize(2, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"2 == platform.NumberOfTraceObjects()");
    let _cmp = cmp_eq_impl_i8(b'B' as i8, (*MockTracingPlatform::get_trace_object(platform, 0)).phase);
    rt::check!(_cmp, v8_fatal, c"'B' == platform.GetTraceObject(0)->phase");
    let _cmp = cmp_eq_impl_str(c"e1".as_ptr(), &raw const (*MockTracingPlatform::get_trace_object(platform, 0)).name);
    rt::check!(_cmp, v8_fatal, c"\"e1\" == platform.GetTraceObject(0)->name");
    check_eq!(
        0,
        (*MockTracingPlatform::get_trace_object(platform, 0)).num_args,
        c"0 == platform.GetTraceObject(0)->num_args"
    );
    let _cmp = cmp_eq_impl_i8(b'E' as i8, (*MockTracingPlatform::get_trace_object(platform, 1)).phase);
    rt::check!(_cmp, v8_fatal, c"'E' == platform.GetTraceObject(1)->phase");
    let _cmp = cmp_eq_impl_str(c"e1".as_ptr(), &raw const (*MockTracingPlatform::get_trace_object(platform, 1)).name);
    rt::check!(_cmp, v8_fatal, c"\"e1\" == platform.GetTraceObject(1)->name");
    check_eq!(
        0,
        (*MockTracingPlatform::get_trace_object(platform, 1)).num_args,
        c"0 == platform.GetTraceObject(1)->num_args"
    );
}

pub unsafe fn test_without_platform_trace_event_no_args() {
    test_trace_event_no_args(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TRACE_EVENT_NO_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_no_args() {
    CcTest::construct(
        REGISTER_TEST_TRACE_EVENT_NO_ARGS.p(),
        Some(test_without_platform_trace_event_no_args),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventNoArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_2::to_fn(&Closure_2 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TRACE_EVENT_NO_ARGS.p());
}

/// Enabled category will add 2 events.
pub static TRACE_EVENT_UNIQUE_ATOMIC117: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC118: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_3 {
    pub _empty: u8,
}

impl Closure_3 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_trace_event_with_one_arg(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC131.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC131.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_arg1_name::<i32>(
            b'B' as i8,
            trace_event_unique_category_group_enabled,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            42,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC132.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC132.p(),
            trace_event_unique_category_group_enabled_2 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_arg1_name::<i32>(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            42,
        );
    }
    let mut trace_event_unique_category_group_enabled_3 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC133.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_3.is_null() {
        trace_event_unique_category_group_enabled_3 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC133.p(),
            trace_event_unique_category_group_enabled_3 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        trace_event::add_trace_event(
            b'B' as i8,
            trace_event_unique_category_group_enabled_3,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            rt::literal(b"abc\0"),
        );
    }
    let mut trace_event_unique_category_group_enabled_4 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC134.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_4.is_null() {
        trace_event_unique_category_group_enabled_4 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC134.p(),
            trace_event_unique_category_group_enabled_4 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_4 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        trace_event::add_trace_event(
            b'E' as i8,
            trace_event_unique_category_group_enabled_4,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            rt::literal(b"abc\0"),
        );
    }
    let _cmp = cmp_eq_impl_i32_usize(4, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"4 == platform.NumberOfTraceObjects()");
    check_eq!(
        1,
        (*MockTracingPlatform::get_trace_object(platform, 0)).num_args,
        c"1 == platform.GetTraceObject(0)->num_args"
    );
    check_eq!(
        1,
        (*MockTracingPlatform::get_trace_object(platform, 1)).num_args,
        c"1 == platform.GetTraceObject(1)->num_args"
    );
    check_eq!(
        1,
        (*MockTracingPlatform::get_trace_object(platform, 2)).num_args,
        c"1 == platform.GetTraceObject(2)->num_args"
    );
    check_eq!(
        1,
        (*MockTracingPlatform::get_trace_object(platform, 3)).num_args,
        c"1 == platform.GetTraceObject(3)->num_args"
    );
}

pub unsafe fn test_without_platform_trace_event_with_one_arg() {
    test_trace_event_with_one_arg(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TRACE_EVENT_WITH_ONE_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_with_one_arg() {
    CcTest::construct(
        REGISTER_TEST_TRACE_EVENT_WITH_ONE_ARG.p(),
        Some(test_without_platform_trace_event_with_one_arg),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventWithOneArg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_3::to_fn(&Closure_3 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TRACE_EVENT_WITH_ONE_ARG.p());
}

pub static TRACE_EVENT_UNIQUE_ATOMIC131: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC132: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC133: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC134: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_4 {
    pub _empty: u8,
}

impl Closure_4 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_trace_event_with_two_args(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC145.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC145.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_arg1_val_i32(
            b'B' as i8,
            trace_event_unique_category_group_enabled,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            42,
            c"arg2".as_ptr(),
            rt::literal(b"abc\0"),
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC146.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC146.p(),
            trace_event_unique_category_group_enabled_2 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_arg1_val_i32(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            42,
            c"arg2".as_ptr(),
            rt::literal(b"abc\0"),
        );
    }
    let mut trace_event_unique_category_group_enabled_3 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC147.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_3.is_null() {
        trace_event_unique_category_group_enabled_3 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC147.p(),
            trace_event_unique_category_group_enabled_3 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_arg1_val_i8(
            b'B' as i8,
            trace_event_unique_category_group_enabled_3,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            rt::literal(b"abc\0"),
            c"arg2".as_ptr(),
            &mut 43,
        );
    }
    let mut trace_event_unique_category_group_enabled_4 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC148.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_4.is_null() {
        trace_event_unique_category_group_enabled_4 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC148.p(),
            trace_event_unique_category_group_enabled_4 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_4 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_arg1_val_i8(
            b'E' as i8,
            trace_event_unique_category_group_enabled_4,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".as_ptr(),
            rt::literal(b"abc\0"),
            c"arg2".as_ptr(),
            &mut 43,
        );
    }
    let _cmp = cmp_eq_impl_i32_usize(4, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"4 == platform.NumberOfTraceObjects()");
    check_eq!(
        2,
        (*MockTracingPlatform::get_trace_object(platform, 0)).num_args,
        c"2 == platform.GetTraceObject(0)->num_args"
    );
    check_eq!(
        2,
        (*MockTracingPlatform::get_trace_object(platform, 1)).num_args,
        c"2 == platform.GetTraceObject(1)->num_args"
    );
    check_eq!(
        2,
        (*MockTracingPlatform::get_trace_object(platform, 2)).num_args,
        c"2 == platform.GetTraceObject(2)->num_args"
    );
    check_eq!(
        2,
        (*MockTracingPlatform::get_trace_object(platform, 3)).num_args,
        c"2 == platform.GetTraceObject(3)->num_args"
    );
}

pub unsafe fn test_without_platform_trace_event_with_two_args() {
    test_trace_event_with_two_args(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TRACE_EVENT_WITH_TWO_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_with_two_args() {
    CcTest::construct(
        REGISTER_TEST_TRACE_EVENT_WITH_TWO_ARGS.p(),
        Some(test_without_platform_trace_event_with_two_args),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventWithTwoArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_4::to_fn(&Closure_4 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TRACE_EVENT_WITH_TWO_ARGS.p());
}

pub static TRACE_EVENT_UNIQUE_ATOMIC145: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC146: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC147: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC148: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_5 {
    pub _empty: u8,
}

impl Closure_5 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_scoped_trace_event(platform: *mut MockTracingPlatform) {
    {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC159.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8-cat".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC159.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"e".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"e".as_ptr(),
                h,
            );
        }
    }
    let _cmp = cmp_eq_impl_i32_usize(1, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"1 == platform.NumberOfTraceObjects()");
    check_eq!(
        0,
        (*MockTracingPlatform::get_trace_object(platform, 0)).num_args,
        c"0 == platform.GetTraceObject(0)->num_args"
    );
    {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC164.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8-cat".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC164.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = trace_event::add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"e1".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
                c"arg1".as_ptr(),
                rt::literal(b"abc\0"),
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"e1".as_ptr(),
                h,
            );
        }
    }
    let _cmp = cmp_eq_impl_i32_usize(2, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"2 == platform.NumberOfTraceObjects()");
    check_eq!(
        1,
        (*MockTracingPlatform::get_trace_object(platform, 1)).num_args,
        c"1 == platform.GetTraceObject(1)->num_args"
    );
    {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC169.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8-cat".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC169.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event_arg1_val_i8(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"e1".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
                c"arg1".as_ptr(),
                rt::literal(b"abc\0"),
                c"arg2".as_ptr(),
                &mut 42,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"e1".as_ptr(),
                h,
            );
        }
    }
    let _cmp = cmp_eq_impl_i32_usize(3, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"3 == platform.NumberOfTraceObjects()");
    check_eq!(
        2,
        (*MockTracingPlatform::get_trace_object(platform, 2)).num_args,
        c"2 == platform.GetTraceObject(2)->num_args"
    );
}

pub unsafe fn test_without_platform_scoped_trace_event() {
    test_scoped_trace_event(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_SCOPED_TRACE_EVENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_scoped_trace_event() {
    CcTest::construct(
        REGISTER_TEST_SCOPED_TRACE_EVENT.p(),
        Some(test_without_platform_scoped_trace_event),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"ScopedTraceEvent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_5::to_fn(&Closure_5 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_SCOPED_TRACE_EVENT.p());
}

pub static TRACE_EVENT_UNIQUE_ATOMIC159: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC164: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC169: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_6 {
    pub _empty: u8,
}

impl Closure_6 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_test_event_with_flow(platform: *mut MockTracingPlatform) {
    {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC178.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8-cat".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC178.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 1 << 8;
            let trace_event_bind_id = TraceID::new(*BIND_ID.p(), &raw mut trace_event_flags);
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"f1".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"f1".as_ptr(),
                h,
            );
        }
    }
    {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC183.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8-cat".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC183.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = (1 << 7) | (1 << 8);
            let trace_event_bind_id = TraceID::new(*BIND_ID.p(), &raw mut trace_event_flags);
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"f2".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"f2".as_ptr(),
                h,
            );
        }
    }
    {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC185.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"v8-cat".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC185.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 1 << 7;
            let trace_event_bind_id = TraceID::new(*BIND_ID.p(), &raw mut trace_event_flags);
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"f3".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"f3".as_ptr(),
                h,
            );
        }
    }
    let _cmp = cmp_eq_impl_i32_usize(3, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"3 == platform.NumberOfTraceObjects()");
    check_eq_3!(
        *BIND_ID.p(),
        (*MockTracingPlatform::get_trace_object(platform, 0)).bind_id,
        c"bind_id == platform.GetTraceObject(0)->bind_id"
    );
    check_eq_2!(
        1 << 8,
        (*MockTracingPlatform::get_trace_object(platform, 0)).flags,
        c"(static_cast<unsigned int>(1 << 8)) == platform.GetTraceObject(0)->flags"
    );
    check_eq_3!(
        *BIND_ID.p(),
        (*MockTracingPlatform::get_trace_object(platform, 1)).bind_id,
        c"bind_id == platform.GetTraceObject(1)->bind_id"
    );
    check_eq_2!((1 << 7) | (1 << 8), (*MockTracingPlatform::get_trace_object(platform, 1)).flags, c"(static_cast<unsigned int>(1 << 7)) | (static_cast<unsigned int>(1 << 8)) == platform.GetTraceObject(1)->flags");
    check_eq_3!(
        *BIND_ID.p(),
        (*MockTracingPlatform::get_trace_object(platform, 2)).bind_id,
        c"bind_id == platform.GetTraceObject(2)->bind_id"
    );
    check_eq_2!(
        1 << 7,
        (*MockTracingPlatform::get_trace_object(platform, 2)).flags,
        c"(static_cast<unsigned int>(1 << 7)) == platform.GetTraceObject(2)->flags"
    );
}

pub unsafe fn test_without_platform_test_event_with_flow() {
    test_test_event_with_flow(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TEST_EVENT_WITH_FLOW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_event_with_flow() {
    CcTest::construct(
        REGISTER_TEST_TEST_EVENT_WITH_FLOW.p(),
        Some(test_without_platform_test_event_with_flow),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TestEventWithFlow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_6::to_fn(&Closure_6 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TEST_EVENT_WITH_FLOW.p());
}

pub static BIND_ID: rt::Global<usize> = rt::Global::new(21);

pub static TRACE_EVENT_UNIQUE_ATOMIC178: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC183: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC185: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_7 {
    pub _empty: u8,
}

impl Closure_7 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_test_event_with_id(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC199.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC199.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = 0 | (1 << 1);
        let trace_event_trace_id = TraceID::new(*EVENT_ID.p(), &raw mut trace_event_flags);
        add_trace_event(
            b'S' as i8,
            trace_event_unique_category_group_enabled,
            c"a1".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC200.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC200.p(),
            trace_event_unique_category_group_enabled_2 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = 0 | (1 << 1);
        let trace_event_trace_id = TraceID::new(*EVENT_ID.p(), &raw mut trace_event_flags);
        add_trace_event(
            b'F' as i8,
            trace_event_unique_category_group_enabled_2,
            c"a1".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
        );
    }
    let _cmp = cmp_eq_impl_i32_usize(2, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"2 == platform.NumberOfTraceObjects()");
    let _cmp = cmp_eq_impl_i8(b'S' as i8, (*MockTracingPlatform::get_trace_object(platform, 0)).phase);
    rt::check!(_cmp, v8_fatal, c"('S') == platform.GetTraceObject(0)->phase");
    check_eq_3!(
        *EVENT_ID.p(),
        (*MockTracingPlatform::get_trace_object(platform, 0)).id,
        c"event_id == platform.GetTraceObject(0)->id"
    );
    let _cmp = cmp_eq_impl_i8(b'F' as i8, (*MockTracingPlatform::get_trace_object(platform, 1)).phase);
    rt::check!(_cmp, v8_fatal, c"('F') == platform.GetTraceObject(1)->phase");
    check_eq_3!(
        *EVENT_ID.p(),
        (*MockTracingPlatform::get_trace_object(platform, 1)).id,
        c"event_id == platform.GetTraceObject(1)->id"
    );
}

pub unsafe fn test_without_platform_test_event_with_id() {
    test_test_event_with_id(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TEST_EVENT_WITH_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_event_with_id() {
    CcTest::construct(
        REGISTER_TEST_TEST_EVENT_WITH_ID.p(),
        Some(test_without_platform_test_event_with_id),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TestEventWithId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_7::to_fn(&Closure_7 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TEST_EVENT_WITH_ID.p());
}

pub static EVENT_ID: rt::Global<usize> = rt::Global::new(21);

pub static TRACE_EVENT_UNIQUE_ATOMIC199: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC200: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_8 {
    pub _empty: u8,
}

impl Closure_8 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_test_event_with_timestamp(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC211.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC211.p(),
            trace_event_unique_category_group_enabled as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_timestamp(
            b'I' as i8,
            trace_event_unique_category_group_enabled,
            c"0arg".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0 | (0 << 2),
            1729,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC213.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC213.p(),
            trace_event_unique_category_group_enabled_2 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        trace_event::add_trace_event_with_timestamp(
            b'I' as i8,
            trace_event_unique_category_group_enabled_2,
            c"1arg".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0 | (0 << 2),
            4104,
            c"val".as_ptr(),
            1,
        );
    }
    let mut trace_event_unique_category_group_enabled_3 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC214.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_3.is_null() {
        trace_event_unique_category_group_enabled_3 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC214.p(),
            trace_event_unique_category_group_enabled_3 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_timestamp_with_arg2_name(
            b'R' as i8,
            trace_event_unique_category_group_enabled_3,
            c"mark".as_ptr(),
            std::ptr::null::<i8>(),
            NO_ID,
            NO_ID,
            0,
            13832,
            c"a".as_ptr(),
            1,
            c"b".as_ptr(),
            &mut 2,
        );
    }
    let mut trace_event_unique_category_group_enabled_4 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC217.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_4.is_null() {
        trace_event_unique_category_group_enabled_4 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC217.p(),
            trace_event_unique_category_group_enabled_4 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_4 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
        let trace_event_trace_id = TraceID::new_i32(5, &raw mut trace_event_flags);
        add_trace_event_with_timestamp(
            b'b' as i8,
            trace_event_unique_category_group_enabled_4,
            c"begin".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
            20683,
        );
    }
    let mut trace_event_unique_category_group_enabled_5 =
        acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC219.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled_5.is_null() {
        trace_event_unique_category_group_enabled_5 = TracingController::dyn_get_category_group_enabled(
            TraceEventHelper::get_tracing_controller(),
            c"v8-cat".as_ptr(),
        );
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC219.p(),
            trace_event_unique_category_group_enabled_5 as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_5 as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
        let trace_event_trace_id = TraceID::new_i32(5, &raw mut trace_event_flags);
        add_trace_event_with_timestamp(
            b'e' as i8,
            trace_event_unique_category_group_enabled_5,
            c"end".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
            32832,
        );
    }
    let _cmp = cmp_eq_impl_i32_usize(5, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"5 == platform.NumberOfTraceObjects()");
    let _cmp = cmp_eq_impl_isize_3(1729, (*MockTracingPlatform::get_trace_object(platform, 0)).timestamp);
    rt::check!(_cmp, v8_fatal, c"1729 == platform.GetTraceObject(0)->timestamp");
    check_eq!(
        0,
        (*MockTracingPlatform::get_trace_object(platform, 0)).num_args,
        c"0 == platform.GetTraceObject(0)->num_args"
    );
    let _cmp = cmp_eq_impl_isize_3(4104, (*MockTracingPlatform::get_trace_object(platform, 1)).timestamp);
    rt::check!(_cmp, v8_fatal, c"4104 == platform.GetTraceObject(1)->timestamp");
    check_eq!(
        1,
        (*MockTracingPlatform::get_trace_object(platform, 1)).num_args,
        c"1 == platform.GetTraceObject(1)->num_args"
    );
    let _cmp = cmp_eq_impl_isize_3(13832, (*MockTracingPlatform::get_trace_object(platform, 2)).timestamp);
    rt::check!(_cmp, v8_fatal, c"13832 == platform.GetTraceObject(2)->timestamp");
    check_eq!(
        2,
        (*MockTracingPlatform::get_trace_object(platform, 2)).num_args,
        c"2 == platform.GetTraceObject(2)->num_args"
    );
    let _cmp = cmp_eq_impl_isize_3(20683, (*MockTracingPlatform::get_trace_object(platform, 3)).timestamp);
    rt::check!(_cmp, v8_fatal, c"20683 == platform.GetTraceObject(3)->timestamp");
    let _cmp = cmp_eq_impl_isize_3(32832, (*MockTracingPlatform::get_trace_object(platform, 4)).timestamp);
    rt::check!(_cmp, v8_fatal, c"32832 == platform.GetTraceObject(4)->timestamp");
}

pub unsafe fn test_without_platform_test_event_with_timestamp() {
    test_test_event_with_timestamp(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_TEST_EVENT_WITH_TIMESTAMP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_event_with_timestamp() {
    CcTest::construct(
        REGISTER_TEST_TEST_EVENT_WITH_TIMESTAMP.p(),
        Some(test_without_platform_test_event_with_timestamp),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TestEventWithTimestamp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_8::to_fn(&Closure_8 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_TEST_EVENT_WITH_TIMESTAMP.p());
}

pub static TRACE_EVENT_UNIQUE_ATOMIC211: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC213: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC214: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC217: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC219: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_9 {
    pub _empty: u8,
}

impl Closure_9 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_builtins_is_trace_category_enabled(platform: *mut MockTracingPlatform) {
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let binding = Context::get_extras_binding_object(LocalContext::arrow(env));
    check!(!binding.base.base.is_empty(), c"!binding.IsEmpty()");
    let undefined = v8_primitive::undefined(isolate);
    let is_trace_category_enabled = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const binding),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"isTraceCategoryEnabled".as_ptr())),
    ))
    .as_function();
    {
        // Test with an enabled category
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(v8_str(c"v8-cat".as_ptr()))];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const is_trace_category_enabled),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            1,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"result->BooleanValue(isolate)"
        );
    }
    {
        // Test with a disabled category
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(v8_str(c"cat".as_ptr()))];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const is_trace_category_enabled),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            1,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            !Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"!result->BooleanValue(isolate)"
        );
    }
    // Test with an enabled utf8 category
    let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(v8_str(c"v8-cat€".as_ptr()))];
    let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const is_trace_category_enabled),
        LocalContext::local(env),
        Local::<Value>::from_local_primitive(undefined),
        1,
        &raw mut argv as *mut Local<Value>,
    ))
    .as_boolean();
    check!(
        Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
        c"result->BooleanValue(isolate)"
    );
}

pub unsafe fn test_without_platform_builtins_is_trace_category_enabled() {
    test_builtins_is_trace_category_enabled(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_BUILTINS_IS_TRACE_CATEGORY_ENABLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_builtins_is_trace_category_enabled() {
    CcTest::construct(
        REGISTER_TEST_BUILTINS_IS_TRACE_CATEGORY_ENABLED.p(),
        Some(test_without_platform_builtins_is_trace_category_enabled),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"BuiltinsIsTraceCategoryEnabled".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_9::to_fn(&Closure_9 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_BUILTINS_IS_TRACE_CATEGORY_ENABLED.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Closure_10 {
    pub _empty: u8,
}

impl Closure_10 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        Self::call(std::ptr::null::<Self>())
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr::<
            unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            MockTracingPlatform,
        >(
            &mut rt::scoped(make_unique::<
                MockTracingPlatform,
                unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>,
            >(MockTracingPlatform::new()))
            .0,
        )
    }
}

pub unsafe fn test_builtins_trace(platform: *mut MockTracingPlatform) {
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::get_current_context(isolate);
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let binding = Context::get_extras_binding_object(LocalContext::arrow(env));
    check!(!binding.base.base.is_empty(), c"!binding.IsEmpty()");
    let undefined = v8_primitive::undefined(isolate);
    let trace = MaybeLocal::<Value>::to_local_checked(&mut Object::get(
        Local::<Object>::arrow(&raw const binding),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"trace".as_ptr())),
    ))
    .as_function();
    let phase = Integer::make(isolate, b'b' as i32);
    // Test with disabled category
    {
        let category = v8_str(c"cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 0)),
            Local::<Value>::from_local_primitive(/* data */ undefined),
        ];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            !Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"!result->BooleanValue(isolate)"
        );
        let _cmp = cmp_eq_impl_i32_usize(0, MockTracingPlatform::number_of_trace_objects(platform));
        rt::check!(_cmp, v8_fatal, c"0 == platform.NumberOfTraceObjects()");
    }
    // Test with enabled category
    {
        let category = v8_str(c"v8-cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let data = Object::make(isolate);
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&raw const data),
            context,
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
            Local::<Value>::from_local(v8_str(c"bar".as_ptr())),
        ));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 123)),
            Local::<Value>::from_local_object(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"result->BooleanValue(isolate)"
        );
        let _cmp = cmp_eq_impl_i32_usize(1, MockTracingPlatform::number_of_trace_objects(platform));
        rt::check!(_cmp, v8_fatal, c"1 == platform.NumberOfTraceObjects()");
        let _cmp = cmp_eq_impl_i32_usize(123, (*MockTracingPlatform::get_trace_object(platform, 0)).id);
        rt::check!(_cmp, v8_fatal, c"123 == platform.GetTraceObject(0)->id");
        let _cmp = cmp_eq_impl_i8(b'b' as i8, (*MockTracingPlatform::get_trace_object(platform, 0)).phase);
        rt::check!(_cmp, v8_fatal, c"'b' == platform.GetTraceObject(0)->phase");
        let _cmp =
            cmp_eq_impl_str(c"name".as_ptr(), &raw const (*MockTracingPlatform::get_trace_object(platform, 0)).name);
        rt::check!(_cmp, v8_fatal, c"\"name\" == platform.GetTraceObject(0)->name");
        check_eq!(
            1,
            (*MockTracingPlatform::get_trace_object(platform, 0)).num_args,
            c"1 == platform.GetTraceObject(0)->num_args"
        );
    }
    // Test with enabled utf8 category
    {
        let category = v8_str(c"v8-cat€".as_ptr());
        let name = v8_str(c"name€".as_ptr());
        let data = Object::make(isolate);
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&raw const data),
            context,
            Local::<Value>::from_local(v8_str(c"foo".as_ptr())),
            Local::<Value>::from_local(v8_str(c"bar".as_ptr())),
        ));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 123)),
            Local::<Value>::from_local_object(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"result->BooleanValue(isolate)"
        );
        let _cmp = cmp_eq_impl_i32_usize(2, MockTracingPlatform::number_of_trace_objects(platform));
        rt::check!(_cmp, v8_fatal, c"2 == platform.NumberOfTraceObjects()");
        let _cmp = cmp_eq_impl_i32_usize(123, (*MockTracingPlatform::get_trace_object(platform, 1)).id);
        rt::check!(_cmp, v8_fatal, c"123 == platform.GetTraceObject(1)->id");
        let _cmp = cmp_eq_impl_i8(b'b' as i8, (*MockTracingPlatform::get_trace_object(platform, 1)).phase);
        rt::check!(_cmp, v8_fatal, c"'b' == platform.GetTraceObject(1)->phase");
        let _cmp =
            cmp_eq_impl_str(c"name€".as_ptr(), &raw const (*MockTracingPlatform::get_trace_object(platform, 1)).name);
        rt::check!(_cmp, v8_fatal, c"\"name\\u20ac\" == platform.GetTraceObject(1)->name");
        check_eq!(
            1,
            (*MockTracingPlatform::get_trace_object(platform, 1)).num_args,
            c"1 == platform.GetTraceObject(1)->num_args"
        );
    }
    // Test with non-JSON-serializable data (e.g. function)
    {
        let category = v8_str(c"v8-cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let data = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
            LocalContext::local(env),
            Some(|info: *const FunctionCallbackInfo<Value>| {}),
            Local::<Data>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ Integer::make(isolate, b'b' as i32)),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 456)),
            Local::<Value>::from_local_function(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"result->BooleanValue(isolate)"
        );
        let _cmp = cmp_eq_impl_i32_usize(3, MockTracingPlatform::number_of_trace_objects(platform));
        rt::check!(_cmp, v8_fatal, c"3 == platform.NumberOfTraceObjects()");
        let _cmp = cmp_eq_impl_i32_usize(456, (*MockTracingPlatform::get_trace_object(platform, 2)).id);
        rt::check!(_cmp, v8_fatal, c"456 == platform.GetTraceObject(2)->id");
        let _cmp = cmp_eq_impl_i8(b'b' as i8, (*MockTracingPlatform::get_trace_object(platform, 2)).phase);
        rt::check!(_cmp, v8_fatal, c"'b' == platform.GetTraceObject(2)->phase");
        check_eq!(
            0,
            (*MockTracingPlatform::get_trace_object(platform, 2)).num_args,
            c"0 == platform.GetTraceObject(2)->num_args"
        );
    }
    // Test with Symbol data
    {
        let category = v8_str(c"v8-cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let data = Symbol::make(isolate, v8_str(c"foo".as_ptr()));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 789)),
            Local::<Value>::from_local_symbol(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
            Local::<Function>::arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::from_local_primitive(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .as_boolean();
        check!(
            Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
            c"result->BooleanValue(isolate)"
        );
        let _cmp = cmp_eq_impl_i32_usize(4, MockTracingPlatform::number_of_trace_objects(platform));
        rt::check!(_cmp, v8_fatal, c"4 == platform.NumberOfTraceObjects()");
        let _cmp = cmp_eq_impl_i32_usize(789, (*MockTracingPlatform::get_trace_object(platform, 3)).id);
        rt::check!(_cmp, v8_fatal, c"789 == platform.GetTraceObject(3)->id");
        check_eq!(
            0,
            (*MockTracingPlatform::get_trace_object(platform, 3)).num_args,
            c"0 == platform.GetTraceObject(3)->num_args"
        );
    }
    // Test with object having toJSON returning undefined
    let category = v8_str(c"v8-cat".as_ptr());
    let name = v8_str(c"name".as_ptr());
    let data = Object::make(isolate);
    let to_json = MaybeLocal::<Function>::to_local_checked(&mut Function::make(
        LocalContext::local(env),
        Some(|info: *const FunctionCallbackInfo<Value>| {
            ReturnValue::<Value>::set_local::<Primitive>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                v8_primitive::undefined(FunctionCallbackInfo::<Value>::get_isolate(info)),
            );
        }),
        Local::<Data>::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ));
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<Object>::arrow(&raw const data),
        LocalContext::local(env),
        Local::<Value>::from_local(v8_str(c"toJSON".as_ptr())),
        Local::<Value>::from_local_function(to_json),
    ));
    let mut argv: [Local<Value>; 5] = [
        Local::<Value>::from_local_integer(/* phase */ phase),
        Local::<Value>::from_local(category),
        Local::<Value>::from_local(name),
        Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 202)),
        Local::<Value>::from_local_object(/* data arg */ data),
    ];
    let result = MaybeLocal::<Value>::to_local_checked(&mut Function::call(
        Local::<Function>::arrow(&raw const trace),
        LocalContext::local(env),
        Local::<Value>::from_local_primitive(undefined),
        5,
        &raw mut argv as *mut Local<Value>,
    ))
    .as_boolean();
    check!(
        Value::boolean_value(Local::<Boolean>::arrow(&raw const result) as *const Value, isolate),
        c"result->BooleanValue(isolate)"
    );
    let _cmp = cmp_eq_impl_i32_usize(5, MockTracingPlatform::number_of_trace_objects(platform));
    rt::check!(_cmp, v8_fatal, c"5 == platform.NumberOfTraceObjects()");
    let _cmp = cmp_eq_impl_i32_usize(202, (*MockTracingPlatform::get_trace_object(platform, 4)).id);
    rt::check!(_cmp, v8_fatal, c"202 == platform.GetTraceObject(4)->id");
    check_eq!(
        0,
        (*MockTracingPlatform::get_trace_object(platform, 4)).num_args,
        c"0 == platform.GetTraceObject(4)->num_args"
    );
}

pub unsafe fn test_without_platform_builtins_trace() {
    test_builtins_trace(V8::get_current_platform() as *mut MockTracingPlatform);
}

pub static REGISTER_TEST_BUILTINS_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_builtins_trace() {
    CcTest::construct(
        REGISTER_TEST_BUILTINS_TRACE.p(),
        Some(test_without_platform_builtins_trace),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"BuiltinsTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Closure_10::to_fn(&Closure_10 { _empty: 0 }),
    );
    rt::at_exit!(REGISTER_TEST_BUILTINS_TRACE.p());
}
