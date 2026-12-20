// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-trace-event.cc

use crate::imports::strncmp;
use crate::include::v8_context::{Context, ExtensionConfiguration};
use crate::include::v8_data::Data;
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{Object, side_effect_type};
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, TaskPriority, TaskRunner,
    ThreadIsolatedAllocator, TracingController, TracingController_TraceStateObserver, TracingController_vtable,
};
use crate::include::v8_primitive::{Boolean, Integer, Primitive, String_, Symbol, Undefined};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::{ObjectTemplate, constructor_behavior};
use crate::include::v8_value::Value;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_ConvertableToTraceFormat, unique_ptr_JobHandle, unique_ptr_MockTraceObject,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority, unique_ptr_TestPlatform,
};
use crate::lib::__vector::vector::vector_unique_ptr_MockTraceObject;
use crate::lib::string::basic_string;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_88ed3,
};
use crate::src::copies::base::logging::{CmpEQImpl_i32_isize, CmpEQImpl_i8_i8};
use crate::src::init::v8::V8;
use crate::src::tracing::trace_event::{
    AddTraceEvent, AddTraceEventWithTimestamp, AddTraceEvent_i8_ptr, ScopedTracer, TraceEventHelper, TraceID,
    kEnabledForEventCallback_CategoryGroupEnabledFlags, kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::test_::cctest::cctest::{CcTest, LocalContext, TestPlatform, v8_str};
use crate::test_::cctest::copies::lib::__memory::unique_ptr::make_unique_MockTraceObject_8786;
use crate::test_::cctest::copies::src::tracing::trace_event::{
    AddTraceEventWithTimestamp_i32, AddTraceEventWithTimestamp_i32_i32, AddTraceEvent_i32_i8_array_ref,
    AddTraceEvent_i8_array_ref, AddTraceEvent_i8_array_ref_i32,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_const_i8_ptr_string_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceObject {
    pub phase: i8,
    pub name: basic_string<i8>,
    pub id: usize,
    pub bind_id: usize,
    pub num_args: i32,
    pub flags: u32,
    pub timestamp: isize,
}

impl MockTraceObject {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).name); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        phase: i8,
        name: *mut basic_string<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        flags: i32,
        timestamp: isize,
    ) {
        (*this).phase = phase;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).name, name);
        (*this).id = id;
        (*this).bind_id = bind_id;
        (*this).num_args = num_args;
        (*this).flags = flags as u32;
        (*this).timestamp = timestamp;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingController {
    pub base: TracingController,
    pub trace_objects_: vector_unique_ptr_MockTraceObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingController_vtable {
    pub destroy: unsafe fn(*mut MockTracingController),
    pub delete: unsafe fn(*mut MockTracingController),
    pub GetCategoryGroupEnabled: unsafe fn(*mut MockTracingController, *const i8) -> *const u8,
    pub AddTraceEvent: unsafe fn(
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
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
    ) -> usize,
    pub AddTraceEventWithTimestamp: unsafe fn(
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
        *mut unique_ptr_ConvertableToTraceFormat,
        u32,
        isize,
    ) -> usize,
    pub UpdateTraceEventDuration: unsafe fn(*mut MockTracingController, *const u8, *const i8, usize),
    pub AddTraceStateObserver: unsafe fn(*mut MockTracingController, *mut TracingController_TraceStateObserver),
    pub RemoveTraceStateObserver: unsafe fn(*mut MockTracingController, *mut TracingController_TraceStateObserver),
}

pub static MockTracingController_VTABLE: rt::Const<(rt::VTable<MockTracingController_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockTracingController_vtable {
            destroy: MockTracingController::dtor,
            delete: |p0| unsafe {
                MockTracingController::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetCategoryGroupEnabled: MockTracingController::GetCategoryGroupEnabled,
            AddTraceEvent: MockTracingController::AddTraceEvent,
            AddTraceEventWithTimestamp: MockTracingController::AddTraceEventWithTimestamp,
            UpdateTraceEventDuration: MockTracingController::UpdateTraceEventDuration,
            AddTraceStateObserver: |p0, p1| unsafe {
                TracingController::AddTraceStateObserver(p0 as *mut TracingController, p1)
            },
            RemoveTraceStateObserver: |p0, p1| unsafe {
                TracingController::RemoveTraceStateObserver(p0 as *mut TracingController, p1)
            },
        },
    },));

impl MockTracingController {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTracingController_VTABLE.0.0.slots as *const rt::Table;
        vector_unique_ptr_MockTraceObject::__Cr_dtor_d069e(&raw mut (*this).trace_objects_);
        TracingController::dtor(this as *mut TracingController);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this =
            Self { base: TracingController::new(), trace_objects_: vector_unique_ptr_MockTraceObject::new() };
        this.base.vptr = &raw const MockTracingController_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AddTraceEvent(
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
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        flags: u32,
    ) -> usize {
        Self::AddTraceEventWithTimestamp(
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
    pub unsafe fn AddTraceEventWithTimestamp(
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
        arg_convertables: *mut unique_ptr_ConvertableToTraceFormat,
        mut flags: u32,
        mut timestamp: isize,
    ) -> usize {
        let mut to: unique_ptr_MockTraceObject = {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), name, rt::zeroed!(allocator<i8>));
            let a_3 = t_2.live();
            make_unique_MockTraceObject_8786(
                phase,
                a_3,
                &raw mut id,
                &raw mut bind_id,
                &raw mut num_args,
                &raw mut flags,
                &raw mut timestamp,
            )
        };
        let _to = rt::guard(&raw mut to);
        vector_unique_ptr_MockTraceObject::__Cr_push_back_T_73067(&raw mut (*this).trace_objects_, &raw mut to);
        0
    }

    #[inline]
    pub unsafe fn UpdateTraceEventDuration(
        this: *mut Self,
        category_enabled_flag: *const u8,
        name: *const i8,
        handle: usize,
    ) {
    }

    #[inline]
    pub unsafe fn GetCategoryGroupEnabled(this: *mut Self, name: *const i8) -> *const u8 {
        if strncmp(name, c"v8-cat".as_ptr(), 6) != 0 {
            MockTracingController_GetCategoryGroupEnabled_no.p()
        } else {
            MockTracingController_GetCategoryGroupEnabled_yes.p()
        }
    }
}

pub static MockTracingController_GetCategoryGroupEnabled_no: rt::Global<u8> = rt::Global::new(0);

pub static MockTracingController_GetCategoryGroupEnabled_yes: rt::Global<u8> = rt::Global::new(7);

impl MockTracingController {
    #[inline]
    pub unsafe fn GetMockTraceObjects(this: *const Self) -> *const vector_unique_ptr_MockTraceObject {
        &raw const (*this).trace_objects_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingPlatform {
    pub base: TestPlatform,
    pub tracing_controller_: MockTracingController,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTracingPlatform_vtable {
    pub destroy: unsafe fn(*mut MockTracingPlatform),
    pub delete: unsafe fn(*mut MockTracingPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockTracingPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MockTracingPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MockTracingPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MockTracingPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MockTracingPlatform) -> i32,
    pub GetForegroundTaskRunner:
        unsafe fn(*mut MockTracingPlatform, *mut Isolate, TaskPriority) -> shared_ptr<TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut MockTracingPlatform, *mut Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MockTracingPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MockTracingPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockTracingPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MockTracingPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MockTracingPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MockTracingPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MockTracingPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MockTracingPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MockTracingPlatform),
    pub GetHighAllocationThroughputObserver:
        unsafe fn(*mut MockTracingPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl:
        unsafe fn(*mut MockTracingPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut MockTracingPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MockTracingPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static MockTracingPlatform_VTABLE: rt::Const<(rt::VTable<MockTracingPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MockTracingPlatform_vtable {
            destroy: MockTracingPlatform::dtor,
            delete: |p0| unsafe {
                MockTracingPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetPageAllocator: |p0| unsafe { TestPlatform::GetPageAllocator(p0 as *mut TestPlatform) },
            GetThreadIsolatedAllocator: |p0| unsafe {
                TestPlatform::GetThreadIsolatedAllocator(p0 as *mut TestPlatform)
            },
            GetZeroSegmentSize: |p0| unsafe { Platform::GetZeroSegmentSize(p0 as *mut Platform) },
            OnCriticalMemoryPressure: |p0| unsafe { TestPlatform::OnCriticalMemoryPressure(p0 as *mut TestPlatform) },
            NumberOfWorkerThreads: |p0| unsafe { TestPlatform::NumberOfWorkerThreads(p0 as *mut TestPlatform) },
            GetForegroundTaskRunner: |p0, p1, p2| unsafe {
                TestPlatform::GetForegroundTaskRunner(p0 as *mut TestPlatform, p1, p2)
            },
            IdleTasksEnabled: |p0, p1| unsafe { TestPlatform::IdleTasksEnabled(p0 as *mut TestPlatform, p1) },
            CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
            CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
            MonotonicallyIncreasingTime: |p0| unsafe {
                TestPlatform::MonotonicallyIncreasingTime(p0 as *mut TestPlatform)
            },
            CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
            CurrentClockTimeMillis: |p0| unsafe { TestPlatform::CurrentClockTimeMillis(p0 as *mut TestPlatform) },
            CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
                Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
            },
            GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
            GetTracingController: MockTracingPlatform::GetTracingController,
            DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
            GetHighAllocationThroughputObserver: |p0| unsafe {
                Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
            },
            CreateJobImpl: |p0, p1, p2, p3| unsafe {
                TestPlatform::CreateJobImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3)
            },
            PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
                TestPlatform::PostTaskOnWorkerThreadImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3)
            },
            PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
                TestPlatform::PostDelayedTaskOnWorkerThreadImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3, p4)
            },
        },
    },));

impl MockTracingPlatform {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TestPlatform::new(), tracing_controller_: MockTracingController::new() };
        this.base.base.vptr = &raw const MockTracingPlatform_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const MockTracingPlatform_VTABLE.0.0.slots as *const rt::Table;
        MockTracingController::dtor(&raw mut (*this).tracing_controller_);
        TestPlatform::dtor(this as *mut TestPlatform);
    }

    #[inline]
    pub unsafe fn GetTracingController(this: *mut Self) -> *mut TracingController {
        &raw mut (*this).tracing_controller_ as *mut TracingController
    }

    #[inline]
    pub unsafe fn NumberOfTraceObjects(this: *mut Self) -> usize {
        vector_unique_ptr_MockTraceObject::size(MockTracingController::GetMockTraceObjects(
            &raw const (*this).tracing_controller_,
        ))
    }

    #[inline]
    pub unsafe fn GetTraceObject(this: *mut Self, index: usize) -> *mut MockTraceObject {
        (*vector_unique_ptr_MockTraceObject::__Cr_at_usize_const_2bde3(
            MockTracingController::GetMockTraceObjects(&raw const (*this).tracing_controller_),
            index,
        ))
        .get()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_108 {
    pub _empty: u8,
}

impl Lambda_108 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTraceEventDisabledCategory(platform: *mut MockTracingPlatform) {
    // Disabled category, will not add events.
    let mut trace_event_unique_category_group_enabled110 =
        Acquire_Load_isize(TestTraceEventDisabledCategory_trace_event_unique_atomic110.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled110.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled110 =
            ((**(this_1 as *const *const TracingController_vtable)).GetCategoryGroupEnabled)(this_1, c"cat".as_ptr());
        Release_Store_isize(
            TestTraceEventDisabledCategory_trace_event_unique_atomic110.p(),
            trace_event_unique_category_group_enabled110 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled110 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent(
            b'B' as i8,
            trace_event_unique_category_group_enabled110,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
        );
    }
    let mut trace_event_unique_category_group_enabled111 =
        Acquire_Load_isize(TestTraceEventDisabledCategory_trace_event_unique_atomic111.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled111.is_null() {
        let this_2 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled111 =
            ((**(this_2 as *const *const TracingController_vtable)).GetCategoryGroupEnabled)(this_2, c"cat".as_ptr());
        Release_Store_isize(
            TestTraceEventDisabledCategory_trace_event_unique_atomic111.p(),
            trace_event_unique_category_group_enabled111 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled111 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent(
            b'E' as i8,
            trace_event_unique_category_group_enabled111,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
        );
    }
    let _cmp = CmpEQImpl_i32_usize(0, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"0 == platform.NumberOfTraceObjects()");
}

pub unsafe fn TestWithoutPlatformTraceEventDisabledCategory() {
    TestTraceEventDisabledCategory(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TraceEventDisabledCategory: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TraceEventDisabledCategory() {
    CcTest::ctor(
        register_test_TraceEventDisabledCategory.p(),
        Some(TestWithoutPlatformTraceEventDisabledCategory),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventDisabledCategory".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_108::to_fn(&Lambda_108 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TraceEventDisabledCategory.p());
}

/// Disabled category, will not add events.
pub static TestTraceEventDisabledCategory_trace_event_unique_atomic110: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventDisabledCategory_trace_event_unique_atomic111: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_115 {
    pub _empty: u8,
}

impl Lambda_115 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTraceEventNoArgs(platform: *mut MockTracingPlatform) {
    // Enabled category will add 2 events.
    let mut trace_event_unique_category_group_enabled117 =
        Acquire_Load_isize(TestTraceEventNoArgs_trace_event_unique_atomic117.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled117.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled117 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_1, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventNoArgs_trace_event_unique_atomic117.p(),
            trace_event_unique_category_group_enabled117 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled117 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent(
            b'B' as i8,
            trace_event_unique_category_group_enabled117,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
        );
    }
    let mut trace_event_unique_category_group_enabled118 =
        Acquire_Load_isize(TestTraceEventNoArgs_trace_event_unique_atomic118.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled118.is_null() {
        let this_2 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled118 = ((**(this_2 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_2, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventNoArgs_trace_event_unique_atomic118.p(),
            trace_event_unique_category_group_enabled118 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled118 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent(
            b'E' as i8,
            trace_event_unique_category_group_enabled118,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
        );
    }
    let _cmp = CmpEQImpl_i32_usize(2, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"2 == platform.NumberOfTraceObjects()");
    let _cmp = CmpEQImpl_i8_i8(b'B' as i8, (*MockTracingPlatform::GetTraceObject(platform, 0)).phase);
    rt::check!(_cmp, V8_Fatal, c"'B' == platform.GetTraceObject(0)->phase");
    let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
        c"e1".as_ptr(),
        &raw const (*MockTracingPlatform::GetTraceObject(platform, 0)).name,
    );
    rt::check!(_cmp, V8_Fatal, c"\"e1\" == platform.GetTraceObject(0)->name");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 0)).num_args);
    rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(0)->num_args");
    let _cmp = CmpEQImpl_i8_i8(b'E' as i8, (*MockTracingPlatform::GetTraceObject(platform, 1)).phase);
    rt::check!(_cmp, V8_Fatal, c"'E' == platform.GetTraceObject(1)->phase");
    let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
        c"e1".as_ptr(),
        &raw const (*MockTracingPlatform::GetTraceObject(platform, 1)).name,
    );
    rt::check!(_cmp, V8_Fatal, c"\"e1\" == platform.GetTraceObject(1)->name");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 1)).num_args);
    rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(1)->num_args");
}

pub unsafe fn TestWithoutPlatformTraceEventNoArgs() {
    TestTraceEventNoArgs(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TraceEventNoArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TraceEventNoArgs() {
    CcTest::ctor(
        register_test_TraceEventNoArgs.p(),
        Some(TestWithoutPlatformTraceEventNoArgs),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventNoArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_115::to_fn(&Lambda_115 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TraceEventNoArgs.p());
}

/// Enabled category will add 2 events.
pub static TestTraceEventNoArgs_trace_event_unique_atomic117: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventNoArgs_trace_event_unique_atomic118: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_130 {
    pub _empty: u8,
}

impl Lambda_130 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTraceEventWithOneArg(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled131 =
        Acquire_Load_isize(TestTraceEventWithOneArg_trace_event_unique_atomic131.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled131.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled131 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_1, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithOneArg_trace_event_unique_atomic131.p(),
            trace_event_unique_category_group_enabled131 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled131 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i8_ptr(
            b'B' as i8,
            trace_event_unique_category_group_enabled131,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            42,
        );
    }
    let mut trace_event_unique_category_group_enabled132 =
        Acquire_Load_isize(TestTraceEventWithOneArg_trace_event_unique_atomic132.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled132.is_null() {
        let this_2 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled132 = ((**(this_2 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_2, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithOneArg_trace_event_unique_atomic132.p(),
            trace_event_unique_category_group_enabled132 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled132 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i8_ptr(
            b'E' as i8,
            trace_event_unique_category_group_enabled132,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            42,
        );
    }
    let mut trace_event_unique_category_group_enabled133 =
        Acquire_Load_isize(TestTraceEventWithOneArg_trace_event_unique_atomic133.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled133.is_null() {
        let this_3 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled133 = ((**(this_3 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_3, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithOneArg_trace_event_unique_atomic133.p(),
            trace_event_unique_category_group_enabled133 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled133 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i8_array_ref(
            b'B' as i8,
            trace_event_unique_category_group_enabled133,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            c"abc".as_ptr() as *const [i8; 4],
        );
    }
    let mut trace_event_unique_category_group_enabled134 =
        Acquire_Load_isize(TestTraceEventWithOneArg_trace_event_unique_atomic134.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled134.is_null() {
        let this_4 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled134 = ((**(this_4 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_4, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithOneArg_trace_event_unique_atomic134.p(),
            trace_event_unique_category_group_enabled134 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled134 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i8_array_ref(
            b'E' as i8,
            trace_event_unique_category_group_enabled134,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            c"abc".as_ptr() as *const [i8; 4],
        );
    }
    let _cmp = CmpEQImpl_i32_usize(4, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"4 == platform.NumberOfTraceObjects()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 0)).num_args);
    rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(0)->num_args");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 1)).num_args);
    rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(1)->num_args");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 2)).num_args);
    rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(2)->num_args");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 3)).num_args);
    rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(3)->num_args");
}

pub unsafe fn TestWithoutPlatformTraceEventWithOneArg() {
    TestTraceEventWithOneArg(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TraceEventWithOneArg: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TraceEventWithOneArg() {
    CcTest::ctor(
        register_test_TraceEventWithOneArg.p(),
        Some(TestWithoutPlatformTraceEventWithOneArg),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventWithOneArg".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_130::to_fn(&Lambda_130 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TraceEventWithOneArg.p());
}

pub static TestTraceEventWithOneArg_trace_event_unique_atomic131: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventWithOneArg_trace_event_unique_atomic132: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventWithOneArg_trace_event_unique_atomic133: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventWithOneArg_trace_event_unique_atomic134: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_144 {
    pub _empty: u8,
}

impl Lambda_144 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTraceEventWithTwoArgs(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled145 =
        Acquire_Load_isize(TestTraceEventWithTwoArgs_trace_event_unique_atomic145.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled145.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled145 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_1, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithTwoArgs_trace_event_unique_atomic145.p(),
            trace_event_unique_category_group_enabled145 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled145 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i32_i8_array_ref(
            b'B' as i8,
            trace_event_unique_category_group_enabled145,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            42,
            c"arg2".as_ptr(),
            c"abc".as_ptr() as *const [i8; 4],
        );
    }
    let mut trace_event_unique_category_group_enabled146 =
        Acquire_Load_isize(TestTraceEventWithTwoArgs_trace_event_unique_atomic146.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled146.is_null() {
        let this_2 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled146 = ((**(this_2 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_2, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithTwoArgs_trace_event_unique_atomic146.p(),
            trace_event_unique_category_group_enabled146 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled146 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i32_i8_array_ref(
            b'E' as i8,
            trace_event_unique_category_group_enabled146,
            c"e1".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            42,
            c"arg2".as_ptr(),
            c"abc".as_ptr() as *const [i8; 4],
        );
    }
    let mut trace_event_unique_category_group_enabled147 =
        Acquire_Load_isize(TestTraceEventWithTwoArgs_trace_event_unique_atomic147.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled147.is_null() {
        let this_3 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled147 = ((**(this_3 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_3, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithTwoArgs_trace_event_unique_atomic147.p(),
            trace_event_unique_category_group_enabled147 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled147 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i8_array_ref_i32(
            b'B' as i8,
            trace_event_unique_category_group_enabled147,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            c"abc".as_ptr() as *const [i8; 4],
            c"arg2".as_ptr(),
            &mut 43,
        );
    }
    let mut trace_event_unique_category_group_enabled148 =
        Acquire_Load_isize(TestTraceEventWithTwoArgs_trace_event_unique_atomic148.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled148.is_null() {
        let this_4 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled148 = ((**(this_4 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_4, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTraceEventWithTwoArgs_trace_event_unique_atomic148.p(),
            trace_event_unique_category_group_enabled148 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled148 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEvent_i8_array_ref_i32(
            b'E' as i8,
            trace_event_unique_category_group_enabled148,
            c"e2".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            c"arg1".as_ptr(),
            c"abc".as_ptr() as *const [i8; 4],
            c"arg2".as_ptr(),
            &mut 43,
        );
    }
    let _cmp = CmpEQImpl_i32_usize(4, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"4 == platform.NumberOfTraceObjects()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*MockTracingPlatform::GetTraceObject(platform, 0)).num_args);
    rt::check!(_cmp, V8_Fatal, c"2 == platform.GetTraceObject(0)->num_args");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*MockTracingPlatform::GetTraceObject(platform, 1)).num_args);
    rt::check!(_cmp, V8_Fatal, c"2 == platform.GetTraceObject(1)->num_args");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*MockTracingPlatform::GetTraceObject(platform, 2)).num_args);
    rt::check!(_cmp, V8_Fatal, c"2 == platform.GetTraceObject(2)->num_args");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*MockTracingPlatform::GetTraceObject(platform, 3)).num_args);
    rt::check!(_cmp, V8_Fatal, c"2 == platform.GetTraceObject(3)->num_args");
}

pub unsafe fn TestWithoutPlatformTraceEventWithTwoArgs() {
    TestTraceEventWithTwoArgs(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TraceEventWithTwoArgs: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TraceEventWithTwoArgs() {
    CcTest::ctor(
        register_test_TraceEventWithTwoArgs.p(),
        Some(TestWithoutPlatformTraceEventWithTwoArgs),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TraceEventWithTwoArgs".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_144::to_fn(&Lambda_144 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TraceEventWithTwoArgs.p());
}

pub static TestTraceEventWithTwoArgs_trace_event_unique_atomic145: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventWithTwoArgs_trace_event_unique_atomic146: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventWithTwoArgs_trace_event_unique_atomic147: rt::Global<isize> = rt::Global::new(0);

pub static TestTraceEventWithTwoArgs_trace_event_unique_atomic148: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_158 {
    pub _empty: u8,
}

impl Lambda_158 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestScopedTraceEvent(platform: *mut MockTracingPlatform) {
    {
        let mut trace_event_unique_category_group_enabled159 =
            Acquire_Load_isize(TestScopedTraceEvent_trace_event_unique_atomic159.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled159.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled159 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"v8-cat".as_ptr()
            );
            Release_Store_isize(
                TestScopedTraceEvent_trace_event_unique_atomic159.p(),
                trace_event_unique_category_group_enabled159 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer159 = ScopedTracer::new();
        let _trace_event_unique_tracer159 = rt::guard(&raw mut trace_event_unique_tracer159);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled159 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled159,
                c"e".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer159,
                trace_event_unique_category_group_enabled159,
                c"e".as_ptr(),
                h,
            );
        }
    }
    let _cmp = CmpEQImpl_i32_usize(1, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"1 == platform.NumberOfTraceObjects()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 0)).num_args);
    rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(0)->num_args");
    {
        let mut trace_event_unique_category_group_enabled164 =
            Acquire_Load_isize(TestScopedTraceEvent_trace_event_unique_atomic164.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled164.is_null() {
            let this_2 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled164 = ((**(this_2 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_2, c"v8-cat".as_ptr()
            );
            Release_Store_isize(
                TestScopedTraceEvent_trace_event_unique_atomic164.p(),
                trace_event_unique_category_group_enabled164 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer164 = ScopedTracer::new();
        let _trace_event_unique_tracer164 = rt::guard(&raw mut trace_event_unique_tracer164);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled164 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent_i8_array_ref(
                b'X' as i8,
                trace_event_unique_category_group_enabled164,
                c"e1".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
                c"arg1".as_ptr(),
                c"abc".as_ptr() as *const [i8; 4],
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer164,
                trace_event_unique_category_group_enabled164,
                c"e1".as_ptr(),
                h,
            );
        }
    }
    let _cmp = CmpEQImpl_i32_usize(2, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"2 == platform.NumberOfTraceObjects()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 1)).num_args);
    rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(1)->num_args");
    {
        let mut trace_event_unique_category_group_enabled169 =
            Acquire_Load_isize(TestScopedTraceEvent_trace_event_unique_atomic169.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled169.is_null() {
            let this_3 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled169 = ((**(this_3 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_3, c"v8-cat".as_ptr()
            );
            Release_Store_isize(
                TestScopedTraceEvent_trace_event_unique_atomic169.p(),
                trace_event_unique_category_group_enabled169 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer169 = ScopedTracer::new();
        let _trace_event_unique_tracer169 = rt::guard(&raw mut trace_event_unique_tracer169);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled169 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent_i8_array_ref_i32(
                b'X' as i8,
                trace_event_unique_category_group_enabled169,
                c"e1".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
                c"arg1".as_ptr(),
                c"abc".as_ptr() as *const [i8; 4],
                c"arg2".as_ptr(),
                &mut 42,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer169,
                trace_event_unique_category_group_enabled169,
                c"e1".as_ptr(),
                h,
            );
        }
    }
    let _cmp = CmpEQImpl_i32_usize(3, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"3 == platform.NumberOfTraceObjects()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*MockTracingPlatform::GetTraceObject(platform, 2)).num_args);
    rt::check!(_cmp, V8_Fatal, c"2 == platform.GetTraceObject(2)->num_args");
}

pub unsafe fn TestWithoutPlatformScopedTraceEvent() {
    TestScopedTraceEvent(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_ScopedTraceEvent: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ScopedTraceEvent() {
    CcTest::ctor(
        register_test_ScopedTraceEvent.p(),
        Some(TestWithoutPlatformScopedTraceEvent),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"ScopedTraceEvent".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_158::to_fn(&Lambda_158 { _empty: 0 }),
    );
    rt::at_exit!(register_test_ScopedTraceEvent.p());
}

pub static TestScopedTraceEvent_trace_event_unique_atomic159: rt::Global<isize> = rt::Global::new(0);

pub static TestScopedTraceEvent_trace_event_unique_atomic164: rt::Global<isize> = rt::Global::new(0);

pub static TestScopedTraceEvent_trace_event_unique_atomic169: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_175 {
    pub _empty: u8,
}

impl Lambda_175 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTestEventWithFlow(platform: *mut MockTracingPlatform) {
    {
        let mut trace_event_unique_category_group_enabled178 =
            Acquire_Load_isize(TestTestEventWithFlow_trace_event_unique_atomic178.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled178.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled178 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"v8-cat".as_ptr()
            );
            Release_Store_isize(
                TestTestEventWithFlow_trace_event_unique_atomic178.p(),
                trace_event_unique_category_group_enabled178 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer178 = ScopedTracer::new();
        let _trace_event_unique_tracer178 = rt::guard(&raw mut trace_event_unique_tracer178);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled178 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 1 << 8;
            let trace_event_bind_id =
                TraceID::new_usize(*TestTestEventWithFlow_bind_id.p(), &raw mut trace_event_flags);
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled178,
                c"f1".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer178,
                trace_event_unique_category_group_enabled178,
                c"f1".as_ptr(),
                h,
            );
        }
    }
    {
        let mut trace_event_unique_category_group_enabled183 =
            Acquire_Load_isize(TestTestEventWithFlow_trace_event_unique_atomic183.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled183.is_null() {
            let this_2 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled183 = ((**(this_2 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_2, c"v8-cat".as_ptr()
            );
            Release_Store_isize(
                TestTestEventWithFlow_trace_event_unique_atomic183.p(),
                trace_event_unique_category_group_enabled183 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer183 = ScopedTracer::new();
        let _trace_event_unique_tracer183 = rt::guard(&raw mut trace_event_unique_tracer183);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled183 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let mut trace_event_flags: u32 = (1 << 7) | (1 << 8);
            let trace_event_bind_id =
                TraceID::new_usize(*TestTestEventWithFlow_bind_id.p(), &raw mut trace_event_flags);
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled183,
                c"f2".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer183,
                trace_event_unique_category_group_enabled183,
                c"f2".as_ptr(),
                h,
            );
        }
    }
    {
        let mut trace_event_unique_category_group_enabled185 =
            Acquire_Load_isize(TestTestEventWithFlow_trace_event_unique_atomic185.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled185.is_null() {
            let this_3 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled185 = ((**(this_3 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_3, c"v8-cat".as_ptr()
            );
            Release_Store_isize(
                TestTestEventWithFlow_trace_event_unique_atomic185.p(),
                trace_event_unique_category_group_enabled185 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer185 = ScopedTracer::new();
        let _trace_event_unique_tracer185 = rt::guard(&raw mut trace_event_unique_tracer185);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled185 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let mut trace_event_flags: u32 = 1 << 7;
            let trace_event_bind_id =
                TraceID::new_usize(*TestTestEventWithFlow_bind_id.p(), &raw mut trace_event_flags);
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled185,
                c"f3".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                trace_event_bind_id.raw_id(),
                trace_event_flags,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer185,
                trace_event_unique_category_group_enabled185,
                c"f3".as_ptr(),
                h,
            );
        }
    }
    let _cmp = CmpEQImpl_i32_usize(3, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"3 == platform.NumberOfTraceObjects()");
    let _cmp = CmpEQImpl_usize_usize(
        *TestTestEventWithFlow_bind_id.p(),
        (*MockTracingPlatform::GetTraceObject(platform, 0)).bind_id,
    );
    rt::check!(_cmp, V8_Fatal, c"bind_id == platform.GetTraceObject(0)->bind_id");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(1 << 8, (*MockTracingPlatform::GetTraceObject(platform, 0)).flags);
    rt::check!(_cmp, V8_Fatal, c"(static_cast<unsigned int>(1 << 8)) == platform.GetTraceObject(0)->flags");
    let _cmp = CmpEQImpl_usize_usize(
        *TestTestEventWithFlow_bind_id.p(),
        (*MockTracingPlatform::GetTraceObject(platform, 1)).bind_id,
    );
    rt::check!(_cmp, V8_Fatal, c"bind_id == platform.GetTraceObject(1)->bind_id");
    let _cmp =
        base_CmpEQImpl_T_T_424_88ed3((1 << 7) | (1 << 8), (*MockTracingPlatform::GetTraceObject(platform, 1)).flags);
    rt::check!(_cmp, V8_Fatal, c"(static_cast<unsigned int>(1 << 7)) | (static_cast<unsigned int>(1 << 8)) == platform.GetTraceObject(1)->flags");
    let _cmp = CmpEQImpl_usize_usize(
        *TestTestEventWithFlow_bind_id.p(),
        (*MockTracingPlatform::GetTraceObject(platform, 2)).bind_id,
    );
    rt::check!(_cmp, V8_Fatal, c"bind_id == platform.GetTraceObject(2)->bind_id");
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(1 << 7, (*MockTracingPlatform::GetTraceObject(platform, 2)).flags);
    rt::check!(_cmp, V8_Fatal, c"(static_cast<unsigned int>(1 << 7)) == platform.GetTraceObject(2)->flags");
}

pub unsafe fn TestWithoutPlatformTestEventWithFlow() {
    TestTestEventWithFlow(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TestEventWithFlow: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestEventWithFlow() {
    CcTest::ctor(
        register_test_TestEventWithFlow.p(),
        Some(TestWithoutPlatformTestEventWithFlow),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TestEventWithFlow".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_175::to_fn(&Lambda_175 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TestEventWithFlow.p());
}

pub static TestTestEventWithFlow_bind_id: rt::Global<usize> = rt::Global::new(21);

pub static TestTestEventWithFlow_trace_event_unique_atomic178: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithFlow_trace_event_unique_atomic183: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithFlow_trace_event_unique_atomic185: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_197 {
    pub _empty: u8,
}

impl Lambda_197 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTestEventWithId(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled199 =
        Acquire_Load_isize(TestTestEventWithId_trace_event_unique_atomic199.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled199.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled199 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_1, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithId_trace_event_unique_atomic199.p(),
            trace_event_unique_category_group_enabled199 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled199 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        let mut trace_event_flags: u32 = 0 | (1 << 1);
        let trace_event_trace_id = TraceID::new_usize(*TestTestEventWithId_event_id.p(), &raw mut trace_event_flags);
        AddTraceEvent(
            b'S' as i8,
            trace_event_unique_category_group_enabled199,
            c"a1".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            kNoId,
            trace_event_flags,
        );
    }
    let mut trace_event_unique_category_group_enabled200 =
        Acquire_Load_isize(TestTestEventWithId_trace_event_unique_atomic200.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled200.is_null() {
        let this_2 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled200 = ((**(this_2 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_2, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithId_trace_event_unique_atomic200.p(),
            trace_event_unique_category_group_enabled200 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled200 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        let mut trace_event_flags: u32 = 0 | (1 << 1);
        let trace_event_trace_id = TraceID::new_usize(*TestTestEventWithId_event_id.p(), &raw mut trace_event_flags);
        AddTraceEvent(
            b'F' as i8,
            trace_event_unique_category_group_enabled200,
            c"a1".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            kNoId,
            trace_event_flags,
        );
    }
    let _cmp = CmpEQImpl_i32_usize(2, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"2 == platform.NumberOfTraceObjects()");
    let _cmp = CmpEQImpl_i8_i8(b'S' as i8, (*MockTracingPlatform::GetTraceObject(platform, 0)).phase);
    rt::check!(_cmp, V8_Fatal, c"('S') == platform.GetTraceObject(0)->phase");
    let _cmp = CmpEQImpl_usize_usize(
        *TestTestEventWithId_event_id.p(),
        (*MockTracingPlatform::GetTraceObject(platform, 0)).id,
    );
    rt::check!(_cmp, V8_Fatal, c"event_id == platform.GetTraceObject(0)->id");
    let _cmp = CmpEQImpl_i8_i8(b'F' as i8, (*MockTracingPlatform::GetTraceObject(platform, 1)).phase);
    rt::check!(_cmp, V8_Fatal, c"('F') == platform.GetTraceObject(1)->phase");
    let _cmp = CmpEQImpl_usize_usize(
        *TestTestEventWithId_event_id.p(),
        (*MockTracingPlatform::GetTraceObject(platform, 1)).id,
    );
    rt::check!(_cmp, V8_Fatal, c"event_id == platform.GetTraceObject(1)->id");
}

pub unsafe fn TestWithoutPlatformTestEventWithId() {
    TestTestEventWithId(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TestEventWithId: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestEventWithId() {
    CcTest::ctor(
        register_test_TestEventWithId.p(),
        Some(TestWithoutPlatformTestEventWithId),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TestEventWithId".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_197::to_fn(&Lambda_197 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TestEventWithId.p());
}

pub static TestTestEventWithId_event_id: rt::Global<usize> = rt::Global::new(21);

pub static TestTestEventWithId_trace_event_unique_atomic199: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithId_trace_event_unique_atomic200: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_209 {
    pub _empty: u8,
}

impl Lambda_209 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestTestEventWithTimestamp(platform: *mut MockTracingPlatform) {
    let mut trace_event_unique_category_group_enabled211 =
        Acquire_Load_isize(TestTestEventWithTimestamp_trace_event_unique_atomic211.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled211.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled211 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_1, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithTimestamp_trace_event_unique_atomic211.p(),
            trace_event_unique_category_group_enabled211 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled211 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEventWithTimestamp(
            b'I' as i8,
            trace_event_unique_category_group_enabled211,
            c"0arg".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0 | (0 << 2),
            1729,
        );
    }
    let mut trace_event_unique_category_group_enabled213 =
        Acquire_Load_isize(TestTestEventWithTimestamp_trace_event_unique_atomic213.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled213.is_null() {
        let this_2 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled213 = ((**(this_2 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_2, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithTimestamp_trace_event_unique_atomic213.p(),
            trace_event_unique_category_group_enabled213 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled213 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEventWithTimestamp_i32(
            b'I' as i8,
            trace_event_unique_category_group_enabled213,
            c"1arg".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0 | (0 << 2),
            4104,
            c"val".as_ptr(),
            1,
        );
    }
    let mut trace_event_unique_category_group_enabled214 =
        Acquire_Load_isize(TestTestEventWithTimestamp_trace_event_unique_atomic214.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled214.is_null() {
        let this_3 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled214 = ((**(this_3 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_3, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithTimestamp_trace_event_unique_atomic214.p(),
            trace_event_unique_category_group_enabled214 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled214 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        AddTraceEventWithTimestamp_i32_i32(
            b'R' as i8,
            trace_event_unique_category_group_enabled214,
            c"mark".as_ptr(),
            std::ptr::null::<i8>(),
            kNoId,
            kNoId,
            0,
            13832,
            c"a".as_ptr(),
            1,
            c"b".as_ptr(),
            &mut 2,
        );
    }
    let mut trace_event_unique_category_group_enabled217 =
        Acquire_Load_isize(TestTestEventWithTimestamp_trace_event_unique_atomic217.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled217.is_null() {
        let this_4 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled217 = ((**(this_4 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_4, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithTimestamp_trace_event_unique_atomic217.p(),
            trace_event_unique_category_group_enabled217 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled217 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
        let trace_event_trace_id = TraceID::new(5, &raw mut trace_event_flags);
        AddTraceEventWithTimestamp(
            b'b' as i8,
            trace_event_unique_category_group_enabled217,
            c"begin".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            kNoId,
            trace_event_flags,
            20683,
        );
    }
    let mut trace_event_unique_category_group_enabled219 =
        Acquire_Load_isize(TestTestEventWithTimestamp_trace_event_unique_atomic219.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled219.is_null() {
        let this_5 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled219 = ((**(this_5 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(this_5, c"v8-cat".as_ptr());
        Release_Store_isize(
            TestTestEventWithTimestamp_trace_event_unique_atomic219.p(),
            trace_event_unique_category_group_enabled219 as usize as isize,
        );
    }
    if (Relaxed_Load_i8(trace_event_unique_category_group_enabled219 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0
    {
        let mut trace_event_flags: u32 = (1 << 0) | (1 << 1);
        let trace_event_trace_id = TraceID::new(5, &raw mut trace_event_flags);
        AddTraceEventWithTimestamp(
            b'e' as i8,
            trace_event_unique_category_group_enabled219,
            c"end".as_ptr(),
            trace_event_trace_id.scope(),
            trace_event_trace_id.raw_id(),
            kNoId,
            trace_event_flags,
            32832,
        );
    }
    let _cmp = CmpEQImpl_i32_usize(5, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"5 == platform.NumberOfTraceObjects()");
    let _cmp = CmpEQImpl_i32_isize(1729, (*MockTracingPlatform::GetTraceObject(platform, 0)).timestamp);
    rt::check!(_cmp, V8_Fatal, c"1729 == platform.GetTraceObject(0)->timestamp");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 0)).num_args);
    rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(0)->num_args");
    let _cmp = CmpEQImpl_i32_isize(4104, (*MockTracingPlatform::GetTraceObject(platform, 1)).timestamp);
    rt::check!(_cmp, V8_Fatal, c"4104 == platform.GetTraceObject(1)->timestamp");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 1)).num_args);
    rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(1)->num_args");
    let _cmp = CmpEQImpl_i32_isize(13832, (*MockTracingPlatform::GetTraceObject(platform, 2)).timestamp);
    rt::check!(_cmp, V8_Fatal, c"13832 == platform.GetTraceObject(2)->timestamp");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, (*MockTracingPlatform::GetTraceObject(platform, 2)).num_args);
    rt::check!(_cmp, V8_Fatal, c"2 == platform.GetTraceObject(2)->num_args");
    let _cmp = CmpEQImpl_i32_isize(20683, (*MockTracingPlatform::GetTraceObject(platform, 3)).timestamp);
    rt::check!(_cmp, V8_Fatal, c"20683 == platform.GetTraceObject(3)->timestamp");
    let _cmp = CmpEQImpl_i32_isize(32832, (*MockTracingPlatform::GetTraceObject(platform, 4)).timestamp);
    rt::check!(_cmp, V8_Fatal, c"32832 == platform.GetTraceObject(4)->timestamp");
}

pub unsafe fn TestWithoutPlatformTestEventWithTimestamp() {
    TestTestEventWithTimestamp(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_TestEventWithTimestamp: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestEventWithTimestamp() {
    CcTest::ctor(
        register_test_TestEventWithTimestamp.p(),
        Some(TestWithoutPlatformTestEventWithTimestamp),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"TestEventWithTimestamp".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_209::to_fn(&Lambda_209 { _empty: 0 }),
    );
    rt::at_exit!(register_test_TestEventWithTimestamp.p());
}

pub static TestTestEventWithTimestamp_trace_event_unique_atomic211: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithTimestamp_trace_event_unique_atomic213: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithTimestamp_trace_event_unique_atomic214: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithTimestamp_trace_event_unique_atomic217: rt::Global<isize> = rt::Global::new(0);

pub static TestTestEventWithTimestamp_trace_event_unique_atomic219: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_236 {
    pub _empty: u8,
}

impl Lambda_236 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestBuiltinsIsTraceCategoryEnabled(platform: *mut MockTracingPlatform) {
    CcTest::InitializeVM();
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let binding = Context::GetExtrasBindingObject(LocalContext::op_arrow(env));
    rt::check!(!binding.base.base.IsEmpty(), V8_Fatal, c"!binding.IsEmpty()");
    let undefined = Undefined(isolate);
    let isTraceCategoryEnabled = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&raw const binding),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"isTraceCategoryEnabled".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    {
        // Test with an enabled category
        let mut argv: [Local<Value>; 1] = [Local::<Value>::new_T_373::<String_>(v8_str(c"v8-cat".as_ptr()))];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const isTraceCategoryEnabled),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            1,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"result->BooleanValue(isolate)"
        );
    }
    {
        // Test with a disabled category
        let mut argv: [Local<Value>; 1] = [Local::<Value>::new_T_373::<String_>(v8_str(c"cat".as_ptr()))];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const isTraceCategoryEnabled),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            1,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            !Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"!result->BooleanValue(isolate)"
        );
    }
    // Test with an enabled utf8 category
    let mut argv: [Local<Value>; 1] = [Local::<Value>::new_T_373::<String_>(v8_str(c"v8-cat€".as_ptr()))];
    let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const isTraceCategoryEnabled),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Primitive>(undefined),
        1,
        &raw mut argv as *mut Local<Value>,
    ))
    .v8_As_const_432_fa655::<Boolean>();
    rt::check!(
        Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
        V8_Fatal,
        c"result->BooleanValue(isolate)"
    );
}

pub unsafe fn TestWithoutPlatformBuiltinsIsTraceCategoryEnabled() {
    TestBuiltinsIsTraceCategoryEnabled(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_BuiltinsIsTraceCategoryEnabled: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuiltinsIsTraceCategoryEnabled() {
    CcTest::ctor(
        register_test_BuiltinsIsTraceCategoryEnabled.p(),
        Some(TestWithoutPlatformBuiltinsIsTraceCategoryEnabled),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"BuiltinsIsTraceCategoryEnabled".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_236::to_fn(&Lambda_236 { _empty: 0 }),
    );
    rt::at_exit!(register_test_BuiltinsIsTraceCategoryEnabled.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lambda_283 {
    pub _empty: u8,
}

impl Lambda_283 {
    #[inline]
    pub unsafe fn __invoke() -> unique_ptr_TestPlatform { Self::call(std::ptr::null::<Self>()) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn() -> unique_ptr_TestPlatform> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self) -> unique_ptr_TestPlatform {
        unique_ptr_TestPlatform::__Cr_new_T_192_5224d::<MockTracingPlatform>(
            &mut rt::scoped(make_unique_T_712::<MockTracingPlatform>(MockTracingPlatform::new())).0,
        )
    }
}

pub unsafe fn TestBuiltinsTrace(platform: *mut MockTracingPlatform) {
    CcTest::InitializeVM();
    let isolate = CcTest::isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let context = Isolate::GetCurrentContext(isolate);
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let binding = Context::GetExtrasBindingObject(LocalContext::op_arrow(env));
    rt::check!(!binding.base.base.IsEmpty(), V8_Fatal, c"!binding.IsEmpty()");
    let undefined = Undefined(isolate);
    let trace = MaybeLocal::<Value>::ToLocalChecked(&mut Object::Get_Local_Context_Local_Value(
        Local::<Object>::op_arrow(&raw const binding),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"trace".as_ptr())),
    ))
    .v8_As_const_432_fa655::<Function>();
    let phase = Integer::New(isolate, b'b' as i32);
    // Test with disabled category
    {
        let category = v8_str(c"cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::new_T_373::<Integer>(/* phase */ phase),
            Local::<Value>::new_T_373::<String_>(category),
            Local::<Value>::new_T_373::<String_>(name),
            Local::<Value>::new_T_373::<Integer>(/* id */ Integer::New(isolate, 0)),
            Local::<Value>::new_T_373::<Primitive>(/* data */ undefined),
        ];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            !Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"!result->BooleanValue(isolate)"
        );
        let _cmp = CmpEQImpl_i32_usize(0, MockTracingPlatform::NumberOfTraceObjects(platform));
        rt::check!(_cmp, V8_Fatal, c"0 == platform.NumberOfTraceObjects()");
    }
    // Test with enabled category
    {
        let category = v8_str(c"v8-cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let data = Object::New(isolate);
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const data),
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
            Local::<Value>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
        ));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::new_T_373::<Integer>(/* phase */ phase),
            Local::<Value>::new_T_373::<String_>(category),
            Local::<Value>::new_T_373::<String_>(name),
            Local::<Value>::new_T_373::<Integer>(/* id */ Integer::New(isolate, 123)),
            Local::<Value>::new_T_373::<Object>(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"result->BooleanValue(isolate)"
        );
        let _cmp = CmpEQImpl_i32_usize(1, MockTracingPlatform::NumberOfTraceObjects(platform));
        rt::check!(_cmp, V8_Fatal, c"1 == platform.NumberOfTraceObjects()");
        let _cmp = CmpEQImpl_i32_usize(123, (*MockTracingPlatform::GetTraceObject(platform, 0)).id);
        rt::check!(_cmp, V8_Fatal, c"123 == platform.GetTraceObject(0)->id");
        let _cmp = CmpEQImpl_i8_i8(b'b' as i8, (*MockTracingPlatform::GetTraceObject(platform, 0)).phase);
        rt::check!(_cmp, V8_Fatal, c"'b' == platform.GetTraceObject(0)->phase");
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
            c"name".as_ptr(),
            &raw const (*MockTracingPlatform::GetTraceObject(platform, 0)).name,
        );
        rt::check!(_cmp, V8_Fatal, c"\"name\" == platform.GetTraceObject(0)->name");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 0)).num_args);
        rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(0)->num_args");
    }
    // Test with enabled utf8 category
    {
        let category = v8_str(c"v8-cat€".as_ptr());
        let name = v8_str(c"name€".as_ptr());
        let data = Object::New(isolate);
        Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<Object>::op_arrow(&raw const data),
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"foo".as_ptr())),
            Local::<Value>::new_T_373::<String_>(v8_str(c"bar".as_ptr())),
        ));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::new_T_373::<Integer>(/* phase */ phase),
            Local::<Value>::new_T_373::<String_>(category),
            Local::<Value>::new_T_373::<String_>(name),
            Local::<Value>::new_T_373::<Integer>(/* id */ Integer::New(isolate, 123)),
            Local::<Value>::new_T_373::<Object>(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"result->BooleanValue(isolate)"
        );
        let _cmp = CmpEQImpl_i32_usize(2, MockTracingPlatform::NumberOfTraceObjects(platform));
        rt::check!(_cmp, V8_Fatal, c"2 == platform.NumberOfTraceObjects()");
        let _cmp = CmpEQImpl_i32_usize(123, (*MockTracingPlatform::GetTraceObject(platform, 1)).id);
        rt::check!(_cmp, V8_Fatal, c"123 == platform.GetTraceObject(1)->id");
        let _cmp = CmpEQImpl_i8_i8(b'b' as i8, (*MockTracingPlatform::GetTraceObject(platform, 1)).phase);
        rt::check!(_cmp, V8_Fatal, c"'b' == platform.GetTraceObject(1)->phase");
        let _cmp = CmpEQImpl_const_i8_ptr_string_ref(
            c"name€".as_ptr(),
            &raw const (*MockTracingPlatform::GetTraceObject(platform, 1)).name,
        );
        rt::check!(_cmp, V8_Fatal, c"\"name\\u20ac\" == platform.GetTraceObject(1)->name");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, (*MockTracingPlatform::GetTraceObject(platform, 1)).num_args);
        rt::check!(_cmp, V8_Fatal, c"1 == platform.GetTraceObject(1)->num_args");
    }
    // Test with non-JSON-serializable data (e.g. function)
    {
        let category = v8_str(c"v8-cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let data = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
            LocalContext::local(env),
            TestBuiltinsTrace_Lambda_371::to_fn(&TestBuiltinsTrace_Lambda_371 { _empty: 0 }),
            Local::<Data>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
        ));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::new_T_373::<Integer>(/* phase */ Integer::New(isolate, b'b' as i32)),
            Local::<Value>::new_T_373::<String_>(category),
            Local::<Value>::new_T_373::<String_>(name),
            Local::<Value>::new_T_373::<Integer>(/* id */ Integer::New(isolate, 456)),
            Local::<Value>::new_T_373::<Function>(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"result->BooleanValue(isolate)"
        );
        let _cmp = CmpEQImpl_i32_usize(3, MockTracingPlatform::NumberOfTraceObjects(platform));
        rt::check!(_cmp, V8_Fatal, c"3 == platform.NumberOfTraceObjects()");
        let _cmp = CmpEQImpl_i32_usize(456, (*MockTracingPlatform::GetTraceObject(platform, 2)).id);
        rt::check!(_cmp, V8_Fatal, c"456 == platform.GetTraceObject(2)->id");
        let _cmp = CmpEQImpl_i8_i8(b'b' as i8, (*MockTracingPlatform::GetTraceObject(platform, 2)).phase);
        rt::check!(_cmp, V8_Fatal, c"'b' == platform.GetTraceObject(2)->phase");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 2)).num_args);
        rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(2)->num_args");
    }
    // Test with Symbol data
    {
        let category = v8_str(c"v8-cat".as_ptr());
        let name = v8_str(c"name".as_ptr());
        let data = Symbol::New(isolate, v8_str(c"foo".as_ptr()));
        let mut argv: [Local<Value>; 5] = [
            Local::<Value>::new_T_373::<Integer>(/* phase */ phase),
            Local::<Value>::new_T_373::<String_>(category),
            Local::<Value>::new_T_373::<String_>(name),
            Local::<Value>::new_T_373::<Integer>(/* id */ Integer::New(isolate, 789)),
            Local::<Value>::new_T_373::<Symbol>(/* data arg */ data),
        ];
        let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
            Local::<Function>::op_arrow(&raw const trace),
            LocalContext::local(env),
            Local::<Value>::new_T_373::<Primitive>(undefined),
            5,
            &raw mut argv as *mut Local<Value>,
        ))
        .v8_As_const_432_fa655::<Boolean>();
        rt::check!(
            Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
            V8_Fatal,
            c"result->BooleanValue(isolate)"
        );
        let _cmp = CmpEQImpl_i32_usize(4, MockTracingPlatform::NumberOfTraceObjects(platform));
        rt::check!(_cmp, V8_Fatal, c"4 == platform.NumberOfTraceObjects()");
        let _cmp = CmpEQImpl_i32_usize(789, (*MockTracingPlatform::GetTraceObject(platform, 3)).id);
        rt::check!(_cmp, V8_Fatal, c"789 == platform.GetTraceObject(3)->id");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 3)).num_args);
        rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(3)->num_args");
    }
    // Test with object having toJSON returning undefined
    let category = v8_str(c"v8-cat".as_ptr());
    let name = v8_str(c"name".as_ptr());
    let data = Object::New(isolate);
    let toJSON = MaybeLocal::<Function>::ToLocalChecked(&mut Function::New(
        LocalContext::local(env),
        TestBuiltinsTrace_Lambda_420::to_fn(&TestBuiltinsTrace_Lambda_420 { _empty: 0 }),
        Local::<Data>::new(),
        0,
        constructor_behavior::kAllow,
        side_effect_type::kHasSideEffect,
    ));
    Maybe::<bool>::v8_FromJust_d919d(&mut Object::Set_Local_Context_Local_Value_Local_Value(
        Local::<Object>::op_arrow(&raw const data),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<String_>(v8_str(c"toJSON".as_ptr())),
        Local::<Value>::new_T_373::<Function>(toJSON),
    ));
    let mut argv: [Local<Value>; 5] = [
        Local::<Value>::new_T_373::<Integer>(/* phase */ phase),
        Local::<Value>::new_T_373::<String_>(category),
        Local::<Value>::new_T_373::<String_>(name),
        Local::<Value>::new_T_373::<Integer>(/* id */ Integer::New(isolate, 202)),
        Local::<Value>::new_T_373::<Object>(/* data arg */ data),
    ];
    let result = MaybeLocal::<Value>::ToLocalChecked(&mut Function::Call(
        Local::<Function>::op_arrow(&raw const trace),
        LocalContext::local(env),
        Local::<Value>::new_T_373::<Primitive>(undefined),
        5,
        &raw mut argv as *mut Local<Value>,
    ))
    .v8_As_const_432_fa655::<Boolean>();
    rt::check!(
        Value::BooleanValue(Local::<Boolean>::op_arrow(&raw const result) as *const Value, isolate),
        V8_Fatal,
        c"result->BooleanValue(isolate)"
    );
    let _cmp = CmpEQImpl_i32_usize(5, MockTracingPlatform::NumberOfTraceObjects(platform));
    rt::check!(_cmp, V8_Fatal, c"5 == platform.NumberOfTraceObjects()");
    let _cmp = CmpEQImpl_i32_usize(202, (*MockTracingPlatform::GetTraceObject(platform, 4)).id);
    rt::check!(_cmp, V8_Fatal, c"202 == platform.GetTraceObject(4)->id");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, (*MockTracingPlatform::GetTraceObject(platform, 4)).num_args);
    rt::check!(_cmp, V8_Fatal, c"0 == platform.GetTraceObject(4)->num_args");
}

pub unsafe fn TestWithoutPlatformBuiltinsTrace() {
    TestBuiltinsTrace(V8::GetCurrentPlatform() as *mut MockTracingPlatform);
}

pub static register_test_BuiltinsTrace: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BuiltinsTrace() {
    CcTest::ctor(
        register_test_BuiltinsTrace.p(),
        Some(TestWithoutPlatformBuiltinsTrace),
        c"../../test/cctest/test-trace-event.cc".as_ptr(),
        c"BuiltinsTrace".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        Lambda_283::to_fn(&Lambda_283 { _empty: 0 }),
    );
    rt::at_exit!(register_test_BuiltinsTrace.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBuiltinsTrace_Lambda_371 {
    pub _empty: u8,
}

impl TestBuiltinsTrace_Lambda_371 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestBuiltinsTrace_Lambda_420 {
    pub _empty: u8,
}

impl TestBuiltinsTrace_Lambda_420 {
    #[inline]
    pub unsafe fn __invoke(info: *const FunctionCallbackInfo<Value>) { Self::call(std::ptr::null::<Self>(), info); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*const FunctionCallbackInfo<Value>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, info: *const FunctionCallbackInfo<Value>) {
        ReturnValue::<Value>::Set_T::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Undefined(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
        );
    }
}
