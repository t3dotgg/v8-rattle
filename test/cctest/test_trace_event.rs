// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-trace-event.cc

use std::ptr;
use crate::imports::strncmp;
use crate::include::v8_primitive;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{Object, SideEffectType};
use crate::include::v8_platform::{
    BlockingType, ConvertableToTraceFormat, HighAllocationThroughputObserver, JobHandle, PageAllocator, Platform,
    ScopedBlockingCall, ScopedBoostablePriority, TaskPriority, TaskRunner, ThreadIsolatedAllocator, TraceStateObserver,
    TracingController,
};
use crate::include::v8_primitive::{Integer, Symbol};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ConstructorBehavior;
use crate::include::v8_value::Value;
use crate::lib::memory::{allocator, default_delete, make_unique, shared_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::vector::VectorMockTraceObject;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::{check, check_eq, check_eq_2, v8_fatal};
use crate::src::init::v8::V8;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, TraceID, add_trace_event, add_trace_event_with_arg1_name,
    add_trace_event_with_arg1_name_3, add_trace_event_with_timestamp,
};
use crate::test_::cctest::cctest::{CcTest, LocalContext, TestPlatform, v8_str};
use crate::test_::cctest::copies::lib::memory::make_unique_with_7_args;
use crate::test_::cctest::copies::src::tracing::trace_event;
use crate::test_::cctest::copies::src::tracing::trace_event::{
    add_trace_event_i32, add_trace_event_i8, add_trace_event_with_timestamp_with_arg2_name,
};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_str;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.name.destroy(); }

    #[inline]
    pub unsafe fn new(
        phase: i8,
        name: Ptr<string>,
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

rt::derives!(MockTracingController, base: TracingController);

impl MockTracingController {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TRACING_CONTROLLER_VTABLE));
        self.trace_objects.destroy_2();
        TracingController::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TracingController::new(), trace_objects: VectorMockTraceObject::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_TRACING_CONTROLLER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn add_trace_event(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
    ) -> usize {
        self.add_trace_event_with_timestamp(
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
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        mut id: usize,
        mut bind_id: usize,
        mut num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        mut flags: u32,
        mut timestamp: isize,
    ) -> usize {
        rt::scoped!(unique_ptr<MockTraceObject, default_delete<MockTraceObject>>, to = {
            rt::scoped!(string, t = string::with_value(name, rt::zeroed!(allocator<i8>)));
            let bind_id_2 = bind_id.p();
            let num_args_2 = num_args.p();
            let flags_2 = flags.p();
            let timestamp_2 = timestamp.p();
            make_unique_with_7_args(phase, t.p(), id.p(), bind_id_2, num_args_2, flags_2, timestamp_2)
        });
        self.trace_objects.push_back(to.p());
        0
    }

    #[inline]
    pub unsafe fn update_trace_event_duration(&self, category_enabled_flag: Ptr<u8>, name: Ptr<i8>, handle: usize) {}

    #[inline]
    pub unsafe fn get_category_group_enabled(&self, name: Ptr<i8>) -> Ptr<u8> {
        if strncmp(name.raw(), c"v8-cat".as_ptr(), 6) != 0 {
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
    pub unsafe fn get_mock_trace_objects(&self) -> Ptr<VectorMockTraceObject> { self.trace_objects.p() }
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
        *mut Ptr<i8>,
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
        *mut Ptr<i8>,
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
        type_info: ptr::null(),
        slots: MockTracingControllerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_category_group_enabled: |p0, p1| unsafe {
                (*p0).get_category_group_enabled(Ptr::new(p1)).raw() as *const u8
            },
            add_trace_event: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12| unsafe {
                (*p0).add_trace_event(
                    p1,
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    p7,
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                    p12,
                )
            },
            add_trace_event_with_timestamp: |p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13| unsafe {
                (*p0).add_trace_event_with_timestamp(
                    p1,
                    Ptr::new(p2),
                    Ptr::new(p3),
                    Ptr::new(p4),
                    p5,
                    p6,
                    p7,
                    Ptr::new(p8),
                    Ptr::new(p9),
                    Ptr::new(p10),
                    Ptr::new(p11),
                    p12,
                    p13,
                )
            },
            update_trace_event_duration: |p0, p1, p2, p3| unsafe {
                (*p0).update_trace_event_duration(Ptr::new(p1), Ptr::new(p2), p3)
            },
            add_trace_state_observer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TracingController).add_trace_state_observer(Ptr::new(p1))
            },
            remove_trace_state_observer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut TracingController).remove_trace_state_observer(Ptr::new(p1))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingPlatform {
    pub base: TestPlatform,
    pub tracing_controller: MockTracingController,
}

rt::derives!(MockTracingPlatform, base: TestPlatform);

impl MockTracingPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestPlatform::new(), tracing_controller: MockTracingController::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_TRACING_PLATFORM_VTABLE));
        this
    }

    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<MockTracingPlatformVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TRACING_PLATFORM_VTABLE));
        self.tracing_controller.destroy();
        TestPlatform::destroy(self);
    }

    #[inline]
    pub unsafe fn get_tracing_controller(&self) -> Ptr<TracingController> { self.tracing_controller.p().cast() }

    #[inline]
    pub unsafe fn number_of_trace_objects(&self) -> usize { self.tracing_controller.get_mock_trace_objects().size() }

    #[inline]
    pub unsafe fn get_trace_object(&self, index: usize) -> Ptr<MockTraceObject> {
        self.tracing_controller.get_mock_trace_objects().at(index).get()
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
        type_info: ptr::null(),
        slots: MockTracingPlatformVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_page_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut TestPlatform).get_page_allocator();
                p_.raw()
            },
            get_thread_isolated_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut TestPlatform).get_thread_isolated_allocator();
                p_.raw()
            },
            get_zero_segment_size: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_zero_segment_size() },
            on_critical_memory_pressure: |p0| unsafe {
                Ptr::new(p0 as *mut TestPlatform).on_critical_memory_pressure()
            },
            number_of_worker_threads: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).number_of_worker_threads() },
            get_foreground_task_runner: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut TestPlatform).get_foreground_task_runner(Ptr::new(p1), TaskPriority::from_raw(p2))
            },
            idle_tasks_enabled: |p0, p1| unsafe { Ptr::new(p0 as *mut TestPlatform).idle_tasks_enabled(Ptr::new(p1)) },
            create_boostable_priority_scope: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).create_boostable_priority_scope()
            },
            create_blocking_scope: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Platform).create_blocking_scope(BlockingType::from_raw(p1))
            },
            monotonically_increasing_time: |p0| unsafe {
                Ptr::new(p0 as *mut TestPlatform).monotonically_increasing_time()
            },
            current_clock_time_milliseconds: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds()
            },
            current_clock_time_millis: |p0| unsafe { Ptr::new(p0 as *mut TestPlatform).current_clock_time_millis() },
            current_clock_time_milliseconds_high_resolution: |p0| unsafe {
                Ptr::new(p0 as *mut Platform).current_clock_time_milliseconds_high_resolution()
            },
            get_stack_trace_printer: |p0| unsafe { Ptr::new(p0 as *mut Platform).get_stack_trace_printer() },
            get_tracing_controller: |p0| unsafe {
                let p_ = (*p0).get_tracing_controller();
                p_.raw()
            },
            dump_without_crashing: |p0| unsafe { Ptr::new(p0 as *mut Platform).dump_without_crashing() },
            get_high_allocation_throughput_observer: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Platform).get_high_allocation_throughput_observer();
                p_.raw()
            },
            create_job_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut TestPlatform).create_job_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            post_task_on_worker_thread_impl: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut TestPlatform).post_task_on_worker_thread_impl(
                    TaskPriority::from_raw(p1),
                    rt::same_bytes(p2),
                    Ptr::new(p3),
                )
            },
            post_delayed_task_on_worker_thread_impl: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut TestPlatform).post_delayed_task_on_worker_thread_impl(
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
pub struct Closure {
    pub _empty: u8,
}

impl Closure {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_trace_event_disabled_category(platform: Ptr<MockTracingPlatform>) {
    // Disabled category, will not add events.
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC110.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC110.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(b'B' as i8, trace_event_unique_category_group_enabled, c"e1".p(), Ptr::null(), NO_ID, NO_ID, 0);
    }
    let mut trace_event_unique_category_group_enabled_2 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC111.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC111.p().raw(),
            trace_event_unique_category_group_enabled_2.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
        );
    }
    check_eq_2!(0, platform.number_of_trace_objects(), c"0 == platform.NumberOfTraceObjects()");
}

pub unsafe fn test_without_platform_trace_event_disabled_category() {
    test_trace_event_disabled_category(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_TRACE_EVENT_DISABLED_CATEGORY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_disabled_category() {
    REGISTER_TEST_TRACE_EVENT_DISABLED_CATEGORY.p().construct(
        Some(test_without_platform_trace_event_disabled_category),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TraceEventDisabledCategory".p(),
        true,
        true,
        Ptr::null(),
        Closure { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_trace_event_no_args(platform: Ptr<MockTracingPlatform>) {
    // Enabled category will add 2 events.
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC117.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC117.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(b'B' as i8, trace_event_unique_category_group_enabled, c"e1".p(), Ptr::null(), NO_ID, NO_ID, 0);
    }
    let mut trace_event_unique_category_group_enabled_2 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC118.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC118.p().raw(),
            trace_event_unique_category_group_enabled_2.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
        );
    }
    check_eq_2!(2, platform.number_of_trace_objects(), c"2 == platform.NumberOfTraceObjects()");
    check_eq!(b'B' as i8, platform.get_trace_object(0).phase, c"'B' == platform.GetTraceObject(0)->phase");
    let _cmp = cmp_eq_impl_str(c"e1".p(), platform.get_trace_object(0).name.p());
    rt::check!(_cmp, v8_fatal, c"\"e1\" == platform.GetTraceObject(0)->name");
    check_eq!(0, platform.get_trace_object(0).num_args, c"0 == platform.GetTraceObject(0)->num_args");
    check_eq!(b'E' as i8, platform.get_trace_object(1).phase, c"'E' == platform.GetTraceObject(1)->phase");
    let _cmp = cmp_eq_impl_str(c"e1".p(), platform.get_trace_object(1).name.p());
    rt::check!(_cmp, v8_fatal, c"\"e1\" == platform.GetTraceObject(1)->name");
    check_eq!(0, platform.get_trace_object(1).num_args, c"0 == platform.GetTraceObject(1)->num_args");
}

pub unsafe fn test_without_platform_trace_event_no_args() {
    test_trace_event_no_args(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_TRACE_EVENT_NO_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_no_args() {
    REGISTER_TEST_TRACE_EVENT_NO_ARGS.p().construct(
        Some(test_without_platform_trace_event_no_args),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TraceEventNoArgs".p(),
        true,
        true,
        Ptr::null(),
        Closure_2 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_trace_event_with_one_arg(platform: Ptr<MockTracingPlatform>) {
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC131.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC131.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_arg1_name(
            b'B' as i8,
            trace_event_unique_category_group_enabled,
            c"e1".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            42,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC132.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC132.p().raw(),
            trace_event_unique_category_group_enabled_2.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_arg1_name(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            42,
        );
    }
    let mut trace_event_unique_category_group_enabled_3 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC133.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_3.is_null() {
        trace_event_unique_category_group_enabled_3 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC133.p().raw(),
            trace_event_unique_category_group_enabled_3.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_arg1_name_3::<[i8; 4], i8>(
            b'B' as i8,
            trace_event_unique_category_group_enabled_3,
            c"e2".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            Ptr::new(rt::literal(b"abc\0")),
        );
    }
    let mut trace_event_unique_category_group_enabled_4 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC134.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_4.is_null() {
        trace_event_unique_category_group_enabled_4 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC134.p().raw(),
            trace_event_unique_category_group_enabled_4.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_4.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_arg1_name_3::<[i8; 4], i8>(
            b'E' as i8,
            trace_event_unique_category_group_enabled_4,
            c"e2".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            Ptr::new(rt::literal(b"abc\0")),
        );
    }
    check_eq_2!(4, platform.number_of_trace_objects(), c"4 == platform.NumberOfTraceObjects()");
    check_eq!(1, platform.get_trace_object(0).num_args, c"1 == platform.GetTraceObject(0)->num_args");
    check_eq!(1, platform.get_trace_object(1).num_args, c"1 == platform.GetTraceObject(1)->num_args");
    check_eq!(1, platform.get_trace_object(2).num_args, c"1 == platform.GetTraceObject(2)->num_args");
    check_eq!(1, platform.get_trace_object(3).num_args, c"1 == platform.GetTraceObject(3)->num_args");
}

pub unsafe fn test_without_platform_trace_event_with_one_arg() {
    test_trace_event_with_one_arg(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_TRACE_EVENT_WITH_ONE_ARG: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_with_one_arg() {
    REGISTER_TEST_TRACE_EVENT_WITH_ONE_ARG.p().construct(
        Some(test_without_platform_trace_event_with_one_arg),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TraceEventWithOneArg".p(),
        true,
        true,
        Ptr::null(),
        Closure_3 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_trace_event_with_two_args(platform: Ptr<MockTracingPlatform>) {
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC145.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC145.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_i32(
            b'B' as i8,
            trace_event_unique_category_group_enabled,
            c"e1".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            42,
            c"arg2".p(),
            Ptr::new(rt::literal(b"abc\0")),
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC146.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC146.p().raw(),
            trace_event_unique_category_group_enabled_2.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_i32(
            b'E' as i8,
            trace_event_unique_category_group_enabled_2,
            c"e1".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            42,
            c"arg2".p(),
            Ptr::new(rt::literal(b"abc\0")),
        );
    }
    let mut trace_event_unique_category_group_enabled_3 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC147.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_3.is_null() {
        trace_event_unique_category_group_enabled_3 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC147.p().raw(),
            trace_event_unique_category_group_enabled_3.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_i8(
            b'B' as i8,
            trace_event_unique_category_group_enabled_3,
            c"e2".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            Ptr::new(rt::literal(b"abc\0")),
            c"arg2".p(),
            Ptr::to(&mut 43),
        );
    }
    let mut trace_event_unique_category_group_enabled_4 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC148.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_4.is_null() {
        trace_event_unique_category_group_enabled_4 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC148.p().raw(),
            trace_event_unique_category_group_enabled_4.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_4.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_i8(
            b'E' as i8,
            trace_event_unique_category_group_enabled_4,
            c"e2".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            c"arg1".p(),
            Ptr::new(rt::literal(b"abc\0")),
            c"arg2".p(),
            Ptr::to(&mut 43),
        );
    }
    check_eq_2!(4, platform.number_of_trace_objects(), c"4 == platform.NumberOfTraceObjects()");
    check_eq!(2, platform.get_trace_object(0).num_args, c"2 == platform.GetTraceObject(0)->num_args");
    check_eq!(2, platform.get_trace_object(1).num_args, c"2 == platform.GetTraceObject(1)->num_args");
    check_eq!(2, platform.get_trace_object(2).num_args, c"2 == platform.GetTraceObject(2)->num_args");
    check_eq!(2, platform.get_trace_object(3).num_args, c"2 == platform.GetTraceObject(3)->num_args");
}

pub unsafe fn test_without_platform_trace_event_with_two_args() {
    test_trace_event_with_two_args(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_TRACE_EVENT_WITH_TWO_ARGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_trace_event_with_two_args() {
    REGISTER_TEST_TRACE_EVENT_WITH_TWO_ARGS.p().construct(
        Some(test_without_platform_trace_event_with_two_args),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TraceEventWithTwoArgs".p(),
        true,
        true,
        Ptr::null(),
        Closure_4 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_scoped_trace_event(platform: Ptr<MockTracingPlatform>) {
    {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC159.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC159.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"e".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"e".p(), h);
        }
    }
    check_eq_2!(1, platform.number_of_trace_objects(), c"1 == platform.NumberOfTraceObjects()");
    check_eq!(0, platform.get_trace_object(0).num_args, c"0 == platform.GetTraceObject(0)->num_args");
    {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC164.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC164.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event_with_arg1_name_3::<[i8; 4], i8>(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"e1".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
                c"arg1".p(),
                Ptr::new(rt::literal(b"abc\0")),
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"e1".p(), h);
        }
    }
    check_eq_2!(2, platform.number_of_trace_objects(), c"2 == platform.NumberOfTraceObjects()");
    check_eq!(1, platform.get_trace_object(1).num_args, c"1 == platform.GetTraceObject(1)->num_args");
    {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC169.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC169.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event_i8(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"e1".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
                c"arg1".p(),
                Ptr::new(rt::literal(b"abc\0")),
                c"arg2".p(),
                Ptr::to(&mut 42),
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"e1".p(), h);
        }
    }
    check_eq_2!(3, platform.number_of_trace_objects(), c"3 == platform.NumberOfTraceObjects()");
    check_eq!(2, platform.get_trace_object(2).num_args, c"2 == platform.GetTraceObject(2)->num_args");
}

pub unsafe fn test_without_platform_scoped_trace_event() { test_scoped_trace_event(V8::get_current_platform().cast()); }

pub static REGISTER_TEST_SCOPED_TRACE_EVENT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_scoped_trace_event() {
    REGISTER_TEST_SCOPED_TRACE_EVENT.p().construct(
        Some(test_without_platform_scoped_trace_event),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"ScopedTraceEvent".p(),
        true,
        true,
        Ptr::null(),
        Closure_5 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_test_event_with_flow(platform: Ptr<MockTracingPlatform>) {
    {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC178.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC178.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 1 << 8;
            let trace_event_bind_id = TraceID::new(*BIND_ID.p(), trace_event_flags.p());
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"f1".p(),
                Ptr::null(),
                NO_ID,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"f1".p(), h);
        }
    }
    {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC183.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC183.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = (1 << 7) | (1 << 8);
            let trace_event_bind_id = TraceID::new(*BIND_ID.p(), trace_event_flags.p());
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"f2".p(),
                Ptr::null(),
                NO_ID,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"f2".p(), h);
        }
    }
    {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC185.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC185.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 1 << 7;
            let trace_event_bind_id = TraceID::new(*BIND_ID.p(), trace_event_flags.p());
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"f3".p(),
                Ptr::null(),
                NO_ID,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"f3".p(), h);
        }
    }
    check_eq_2!(3, platform.number_of_trace_objects(), c"3 == platform.NumberOfTraceObjects()");
    check_eq!(*BIND_ID.p(), platform.get_trace_object(0).bind_id, c"bind_id == platform.GetTraceObject(0)->bind_id");
    check_eq!(
        1 << 8,
        platform.get_trace_object(0).flags,
        c"(static_cast<unsigned int>(1 << 8)) == platform.GetTraceObject(0)->flags"
    );
    check_eq!(*BIND_ID.p(), platform.get_trace_object(1).bind_id, c"bind_id == platform.GetTraceObject(1)->bind_id");
    check_eq!((1 << 7) | (1 << 8), platform.get_trace_object(1).flags, c"(static_cast<unsigned int>(1 << 7)) | (static_cast<unsigned int>(1 << 8)) == platform.GetTraceObject(1)->flags");
    check_eq!(*BIND_ID.p(), platform.get_trace_object(2).bind_id, c"bind_id == platform.GetTraceObject(2)->bind_id");
    check_eq!(
        1 << 7,
        platform.get_trace_object(2).flags,
        c"(static_cast<unsigned int>(1 << 7)) == platform.GetTraceObject(2)->flags"
    );
}

pub unsafe fn test_without_platform_test_event_with_flow() {
    test_test_event_with_flow(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_TEST_EVENT_WITH_FLOW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_event_with_flow() {
    REGISTER_TEST_TEST_EVENT_WITH_FLOW.p().construct(
        Some(test_without_platform_test_event_with_flow),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TestEventWithFlow".p(),
        true,
        true,
        Ptr::null(),
        Closure_6 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_test_event_with_id(platform: Ptr<MockTracingPlatform>) {
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC199.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC199.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = 0 | (1 << 1);
        let trace_event_trace_id = TraceID::new(*EVENT_ID.p(), trace_event_flags.p());
        add_trace_event(
            b'S' as i8,
            trace_event_unique_category_group_enabled,
            c"a1".p(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC200.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC200.p().raw(),
            trace_event_unique_category_group_enabled_2.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = 0 | (1 << 1);
        let trace_event_trace_id = TraceID::new(*EVENT_ID.p(), trace_event_flags.p());
        add_trace_event(
            b'F' as i8,
            trace_event_unique_category_group_enabled_2,
            c"a1".p(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
        );
    }
    check_eq_2!(2, platform.number_of_trace_objects(), c"2 == platform.NumberOfTraceObjects()");
    check_eq!(b'S' as i8, platform.get_trace_object(0).phase, c"('S') == platform.GetTraceObject(0)->phase");
    check_eq!(*EVENT_ID.p(), platform.get_trace_object(0).id, c"event_id == platform.GetTraceObject(0)->id");
    check_eq!(b'F' as i8, platform.get_trace_object(1).phase, c"('F') == platform.GetTraceObject(1)->phase");
    check_eq!(*EVENT_ID.p(), platform.get_trace_object(1).id, c"event_id == platform.GetTraceObject(1)->id");
}

pub unsafe fn test_without_platform_test_event_with_id() { test_test_event_with_id(V8::get_current_platform().cast()); }

pub static REGISTER_TEST_TEST_EVENT_WITH_ID: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_event_with_id() {
    REGISTER_TEST_TEST_EVENT_WITH_ID.p().construct(
        Some(test_without_platform_test_event_with_id),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TestEventWithId".p(),
        true,
        true,
        Ptr::null(),
        Closure_7 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_test_event_with_timestamp(platform: Ptr<MockTracingPlatform>) {
    let mut trace_event_unique_category_group_enabled =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC211.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled.is_null() {
        trace_event_unique_category_group_enabled =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC211.p().raw(),
            trace_event_unique_category_group_enabled.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_timestamp(
            b'I' as i8,
            trace_event_unique_category_group_enabled,
            c"0arg".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0 | (0 << 2),
            1729,
        );
    }
    let mut trace_event_unique_category_group_enabled_2 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC213.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_2.is_null() {
        trace_event_unique_category_group_enabled_2 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC213.p().raw(),
            trace_event_unique_category_group_enabled_2.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        trace_event::add_trace_event_with_timestamp(
            b'I' as i8,
            trace_event_unique_category_group_enabled_2,
            c"1arg".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0 | (0 << 2),
            4104,
            c"val".p(),
            1,
        );
    }
    let mut trace_event_unique_category_group_enabled_3 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC214.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_3.is_null() {
        trace_event_unique_category_group_enabled_3 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC214.p().raw(),
            trace_event_unique_category_group_enabled_3.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        add_trace_event_with_timestamp_with_arg2_name(
            b'R' as i8,
            trace_event_unique_category_group_enabled_3,
            c"mark".p(),
            Ptr::null(),
            NO_ID,
            NO_ID,
            0,
            13832,
            c"a".p(),
            1,
            c"b".p(),
            Ptr::to(&mut 2),
        );
    }
    let mut trace_event_unique_category_group_enabled_4 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC217.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_4.is_null() {
        trace_event_unique_category_group_enabled_4 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC217.p().raw(),
            trace_event_unique_category_group_enabled_4.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_4.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
        let trace_event_trace_id = TraceID::new_i32(5, trace_event_flags.p());
        add_trace_event_with_timestamp(
            b'b' as i8,
            trace_event_unique_category_group_enabled_4,
            c"begin".p(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
            20683,
        );
    }
    let mut trace_event_unique_category_group_enabled_5 =
        Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC219.p().raw()) as usize as *mut u8);
    if trace_event_unique_category_group_enabled_5.is_null() {
        trace_event_unique_category_group_enabled_5 =
            TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8-cat".p());
        release_store_isize(
            TRACE_EVENT_UNIQUE_ATOMIC219.p().raw(),
            trace_event_unique_category_group_enabled_5.raw() as usize as isize,
        );
    }
    if (relaxed_load_i8(trace_event_unique_category_group_enabled_5.raw() as *const i8) as i32
        & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
            | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
        != 0
    {
        let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
        let trace_event_trace_id = TraceID::new_i32(5, trace_event_flags.p());
        add_trace_event_with_timestamp(
            b'e' as i8,
            trace_event_unique_category_group_enabled_5,
            c"end".p(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            NO_ID,
            trace_event_flags,
            32832,
        );
    }
    check_eq_2!(5, platform.number_of_trace_objects(), c"5 == platform.NumberOfTraceObjects()");
    check_eq!(1729, platform.get_trace_object(0).timestamp, c"1729 == platform.GetTraceObject(0)->timestamp");
    check_eq!(0, platform.get_trace_object(0).num_args, c"0 == platform.GetTraceObject(0)->num_args");
    check_eq!(4104, platform.get_trace_object(1).timestamp, c"4104 == platform.GetTraceObject(1)->timestamp");
    check_eq!(1, platform.get_trace_object(1).num_args, c"1 == platform.GetTraceObject(1)->num_args");
    check_eq!(13832, platform.get_trace_object(2).timestamp, c"13832 == platform.GetTraceObject(2)->timestamp");
    check_eq!(2, platform.get_trace_object(2).num_args, c"2 == platform.GetTraceObject(2)->num_args");
    check_eq!(20683, platform.get_trace_object(3).timestamp, c"20683 == platform.GetTraceObject(3)->timestamp");
    check_eq!(32832, platform.get_trace_object(4).timestamp, c"32832 == platform.GetTraceObject(4)->timestamp");
}

pub unsafe fn test_without_platform_test_event_with_timestamp() {
    test_test_event_with_timestamp(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_TEST_EVENT_WITH_TIMESTAMP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_event_with_timestamp() {
    REGISTER_TEST_TEST_EVENT_WITH_TIMESTAMP.p().construct(
        Some(test_without_platform_test_event_with_timestamp),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"TestEventWithTimestamp".p(),
        true,
        true,
        Ptr::null(),
        Closure_8 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_builtins_is_trace_category_enabled(platform: Ptr<MockTracingPlatform>) {
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let binding = env.arrow().get_extras_binding_object();
    check!(!binding.base.is_empty(), c"!binding.IsEmpty()");
    let undefined = v8_primitive::undefined(isolate);
    let is_trace_category_enabled =
        Ptr::to(&mut binding.get(env.local(), Local::from_local(v8_str(c"isTraceCategoryEnabled".p()))))
            .to_local_checked()
            .as_function();
    {
        // Test with an enabled category
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(v8_str(c"v8-cat".p()))];
        let result = Ptr::to(&mut is_trace_category_enabled.call(
            env.local(),
            Local::from_local_primitive(undefined),
            1,
            argv.p().cast(),
        ))
        .to_local_checked()
        .as_boolean();
        check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
    }
    {
        // Test with a disabled category
        let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(v8_str(c"cat".p()))];
        let result = Ptr::to(&mut is_trace_category_enabled.call(
            env.local(),
            Local::from_local_primitive(undefined),
            1,
            argv.p().cast(),
        ))
        .to_local_checked()
        .as_boolean();
        check!(!result.boolean_value(isolate), c"!result->BooleanValue(isolate)");
    }
    // Test with an enabled utf8 category
    let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local(v8_str(c"v8-cat€".p()))];
    let result = Ptr::to(&mut is_trace_category_enabled.call(
        env.local(),
        Local::from_local_primitive(undefined),
        1,
        argv.p().cast(),
    ))
    .to_local_checked()
    .as_boolean();
    check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
}

pub unsafe fn test_without_platform_builtins_is_trace_category_enabled() {
    test_builtins_is_trace_category_enabled(V8::get_current_platform().cast());
}

pub static REGISTER_TEST_BUILTINS_IS_TRACE_CATEGORY_ENABLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_builtins_is_trace_category_enabled() {
    REGISTER_TEST_BUILTINS_IS_TRACE_CATEGORY_ENABLED.p().construct(
        Some(test_without_platform_builtins_is_trace_category_enabled),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"BuiltinsIsTraceCategoryEnabled".p(),
        true,
        true,
        Ptr::null(),
        Closure_9 { _empty: 0 }.to_fn(),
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
    pub unsafe fn __invoke() -> unique_ptr<TestPlatform, default_delete<TestPlatform>> { rt::zeroed!(Self).call() }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn() -> unique_ptr<TestPlatform, default_delete<TestPlatform>>> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(&self) -> unique_ptr<TestPlatform, default_delete<TestPlatform>> {
        unique_ptr::<TestPlatform, default_delete<TestPlatform>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<MockTracingPlatform, default_delete<MockTracingPlatform>>>(
                MockTracingPlatform::new(),
            ))
            .0,
        ))
    }
}

pub unsafe fn test_builtins_trace(platform: Ptr<MockTracingPlatform>) {
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let context = isolate.get_current_context();
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let binding = env.arrow().get_extras_binding_object();
    check!(!binding.base.is_empty(), c"!binding.IsEmpty()");
    let undefined = v8_primitive::undefined(isolate);
    let trace = Ptr::to(&mut binding.get(env.local(), Local::from_local(v8_str(c"trace".p()))))
        .to_local_checked()
        .as_function();
    let phase = Integer::make(isolate, b'b' as i32);
    // Test with disabled category
    {
        let category = v8_str(c"cat".p());
        let name = v8_str(c"name".p());
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 0)),
            Local::<Value>::from_local_primitive(/* data */ undefined),
        ];
        let result = Ptr::to(&mut trace.call(env.local(), Local::from_local_primitive(undefined), 5, argv.p().cast()))
            .to_local_checked()
            .as_boolean();
        check!(!result.boolean_value(isolate), c"!result->BooleanValue(isolate)");
        check_eq_2!(0, platform.number_of_trace_objects(), c"0 == platform.NumberOfTraceObjects()");
    }
    // Test with enabled category
    {
        let category = v8_str(c"v8-cat".p());
        let name = v8_str(c"name".p());
        let data = Object::make(isolate);
        Ptr::to(&mut data.set(context, Local::from_local(v8_str(c"foo".p())), Local::from_local(v8_str(c"bar".p()))))
            .from_just_move();
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 123)),
            Local::<Value>::from_local_object(/* data arg */ data),
        ];
        let result = Ptr::to(&mut trace.call(env.local(), Local::from_local_primitive(undefined), 5, argv.p().cast()))
            .to_local_checked()
            .as_boolean();
        check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
        check_eq_2!(1, platform.number_of_trace_objects(), c"1 == platform.NumberOfTraceObjects()");
        check_eq_2!(123, platform.get_trace_object(0).id, c"123 == platform.GetTraceObject(0)->id");
        check_eq!(b'b' as i8, platform.get_trace_object(0).phase, c"'b' == platform.GetTraceObject(0)->phase");
        let _cmp = cmp_eq_impl_str(c"name".p(), platform.get_trace_object(0).name.p());
        rt::check!(_cmp, v8_fatal, c"\"name\" == platform.GetTraceObject(0)->name");
        check_eq!(1, platform.get_trace_object(0).num_args, c"1 == platform.GetTraceObject(0)->num_args");
    }
    // Test with enabled utf8 category
    {
        let category = v8_str(c"v8-cat€".p());
        let name = v8_str(c"name€".p());
        let data = Object::make(isolate);
        Ptr::to(&mut data.set(context, Local::from_local(v8_str(c"foo".p())), Local::from_local(v8_str(c"bar".p()))))
            .from_just_move();
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 123)),
            Local::<Value>::from_local_object(/* data arg */ data),
        ];
        let result = Ptr::to(&mut trace.call(env.local(), Local::from_local_primitive(undefined), 5, argv.p().cast()))
            .to_local_checked()
            .as_boolean();
        check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
        check_eq_2!(2, platform.number_of_trace_objects(), c"2 == platform.NumberOfTraceObjects()");
        check_eq_2!(123, platform.get_trace_object(1).id, c"123 == platform.GetTraceObject(1)->id");
        check_eq!(b'b' as i8, platform.get_trace_object(1).phase, c"'b' == platform.GetTraceObject(1)->phase");
        let _cmp = cmp_eq_impl_str(c"name€".p(), platform.get_trace_object(1).name.p());
        rt::check!(_cmp, v8_fatal, c"\"name\\u20ac\" == platform.GetTraceObject(1)->name");
        check_eq!(1, platform.get_trace_object(1).num_args, c"1 == platform.GetTraceObject(1)->num_args");
    }
    // Test with non-JSON-serializable data (e.g. function)
    {
        let category = v8_str(c"v8-cat".p());
        let name = v8_str(c"name".p());
        let data = Ptr::to(&mut Function::make(
            env.local(),
            Some(|info: *const FunctionCallbackInfo<Value>| {}),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
        ))
        .to_local_checked();
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ Integer::make(isolate, b'b' as i32)),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 456)),
            Local::<Value>::from_local_function(/* data arg */ data),
        ];
        let result = Ptr::to(&mut trace.call(env.local(), Local::from_local_primitive(undefined), 5, argv.p().cast()))
            .to_local_checked()
            .as_boolean();
        check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
        check_eq_2!(3, platform.number_of_trace_objects(), c"3 == platform.NumberOfTraceObjects()");
        check_eq_2!(456, platform.get_trace_object(2).id, c"456 == platform.GetTraceObject(2)->id");
        check_eq!(b'b' as i8, platform.get_trace_object(2).phase, c"'b' == platform.GetTraceObject(2)->phase");
        check_eq!(0, platform.get_trace_object(2).num_args, c"0 == platform.GetTraceObject(2)->num_args");
    }
    // Test with Symbol data
    {
        let category = v8_str(c"v8-cat".p());
        let name = v8_str(c"name".p());
        let data = Symbol::make(isolate, v8_str(c"foo".p()));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::from_local_integer(/* phase */ phase),
            Local::<Value>::from_local(category),
            Local::<Value>::from_local(name),
            Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 789)),
            Local::<Value>::from_local_symbol(/* data arg */ data),
        ];
        let result = Ptr::to(&mut trace.call(env.local(), Local::from_local_primitive(undefined), 5, argv.p().cast()))
            .to_local_checked()
            .as_boolean();
        check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
        check_eq_2!(4, platform.number_of_trace_objects(), c"4 == platform.NumberOfTraceObjects()");
        check_eq_2!(789, platform.get_trace_object(3).id, c"789 == platform.GetTraceObject(3)->id");
        check_eq!(0, platform.get_trace_object(3).num_args, c"0 == platform.GetTraceObject(3)->num_args");
    }
    // Test with object having toJSON returning undefined
    let category = v8_str(c"v8-cat".p());
    let name = v8_str(c"name".p());
    let data = Object::make(isolate);
    let to_json = Ptr::to(&mut Function::make(
        env.local(),
        Some(|info: *const FunctionCallbackInfo<Value>| {
            let info = Ptr::new(info);
            Ptr::to(&mut info.get_return_value()).set_local(v8_primitive::undefined(info.get_isolate()));
        }),
        Local::new(),
        0,
        ConstructorBehavior::Allow,
        SideEffectType::HasSideEffect,
    ))
    .to_local_checked();
    Ptr::to(&mut data.set(env.local(), Local::from_local(v8_str(c"toJSON".p())), Local::from_local_function(to_json)))
        .from_just_move();
    let mut argv: [Local<Value>; 5] = [
        Local::<Value>::from_local_integer(/* phase */ phase),
        Local::<Value>::from_local(category),
        Local::<Value>::from_local(name),
        Local::<Value>::from_local_integer(/* id */ Integer::make(isolate, 202)),
        Local::<Value>::from_local_object(/* data arg */ data),
    ];
    let result = Ptr::to(&mut trace.call(env.local(), Local::from_local_primitive(undefined), 5, argv.p().cast()))
        .to_local_checked()
        .as_boolean();
    check!(result.boolean_value(isolate), c"result->BooleanValue(isolate)");
    check_eq_2!(5, platform.number_of_trace_objects(), c"5 == platform.NumberOfTraceObjects()");
    check_eq_2!(202, platform.get_trace_object(4).id, c"202 == platform.GetTraceObject(4)->id");
    check_eq!(0, platform.get_trace_object(4).num_args, c"0 == platform.GetTraceObject(4)->num_args");
}

pub unsafe fn test_without_platform_builtins_trace() { test_builtins_trace(V8::get_current_platform().cast()); }

pub static REGISTER_TEST_BUILTINS_TRACE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_builtins_trace() {
    REGISTER_TEST_BUILTINS_TRACE.p().construct(
        Some(test_without_platform_builtins_trace),
        c"../../test/cctest/test-trace-event.cc".p(),
        c"BuiltinsTrace".p(),
        true,
        true,
        Ptr::null(),
        Closure_10 { _empty: 0 }.to_fn(),
    );
    rt::at_exit!(REGISTER_TEST_BUILTINS_TRACE.p());
}
