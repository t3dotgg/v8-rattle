// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/tracing-unittest.cc

use std::ptr;
use crate::include::v8_platform;
use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::libplatform::v8_tracing::{
    TraceBuffer, TraceBufferChunk, TraceConfig, TraceObject, TraceWriter, TracingController,
};
use crate::include::v8_platform::{ConvertableToTraceFormat, Platform, TraceStateObserver};
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::memory::{
    UniquePtrPlatformTracingTestAddTraceEventMultiThreadedTest, UniquePtrPlatformTracingTestTestJSONTraceWriterTest,
    UniquePtrPlatformTracingTestTestJSONTraceWriterWithCustomtagTest,
    UniquePtrPlatformTracingTestTestTraceBufferRingBufferTest, UniquePtrPlatformTracingTestTestTraceConfigTest,
    UniquePtrPlatformTracingTestTestTraceObjectTest,
    UniquePtrPlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest,
    UniquePtrPlatformTracingTestTestTracingControllerTest, UniquePtrPlatformTracingTestTracingObserversTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::ostream::print_str;
use crate::lib::sstream::ostringstream;
use crate::lib::string::{add_str, add_string, add_string_string, string};
use crate::lib::vector::vector;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::{check_eq, check_eq_2, check_ne, check_not_null, check_null, v8_fatal};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::lib::memory::make_unique_tracing_controller;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::{DefaultPlatform, new_default_platform};
use crate::src::libplatform::tracing::trace_buffer::TraceBufferRingBuffer;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, TraceStringWithCopy, add_trace_event, add_trace_event_with_arg1_name,
    add_trace_event_with_arg1_name_2, add_trace_event_with_arg1_name_3,
};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::tracing::trace_event::{
    add_trace_event_convertable_to_trace_format_mock, add_trace_event_str, add_trace_event_trace_string_with_copy,
    add_trace_event_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_platform_tracing_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest {
    pub base: TestWithPlatform,
}

rt::derives!(PlatformTracingTest, base: TestWithPlatform);

impl PlatformTracingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PLATFORM_TRACING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest),
    pub delete: unsafe fn(*mut PlatformTracingTest),
    pub set_up: unsafe fn(*mut PlatformTracingTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTest),
    pub test_body: unsafe fn(*mut PlatformTracingTest),
    pub setup: unsafe fn(*mut PlatformTracingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_VTABLE: rt::Const<(rt::VTable<PlatformTracingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PlatformTracingTestVtable {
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
pub struct PlatformTracingTestTestTraceConfigTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestTraceConfigTest, base: PlatformTracingTest);

impl PlatformTracingTestTestTraceConfigTest {
    pub unsafe fn test_body(&self) {
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
        trace_config.add_included_category(c"v8".p());
        trace_config.add_included_category(c"disabled-by-default-v8.runtime".p());
        check_eq!(trace_config.is_systrace_enabled(), false, c"trace_config->IsSystraceEnabled() == false");
        check_eq!(
            trace_config.is_argument_filter_enabled(),
            false,
            c"trace_config->IsArgumentFilterEnabled() == false"
        );
        check_eq!(
            trace_config.is_category_group_enabled(c"v8".p()),
            true,
            c"trace_config->IsCategoryGroupEnabled(\"v8\") == true"
        );
        check_eq!(
            trace_config.is_category_group_enabled(c"v8.cpu_profile".p()),
            false,
            c"trace_config->IsCategoryGroupEnabled(\"v8.cpu_profile\") == false"
        );
        check_eq!(
            trace_config.is_category_group_enabled(c"disabled-by-default-v8.runtime".p()),
            true,
            c"trace_config->IsCategoryGroupEnabled( \"disabled-by-default-\" \"v8.runtime\") == true"
        );
        check_eq!(
            trace_config.is_category_group_enabled(c"v8,v8.cpu_profile".p()),
            true,
            c"trace_config->IsCategoryGroupEnabled(\"v8,v8.cpu_profile\") == true"
        );
        check_eq!(
            trace_config.is_category_group_enabled(c"v8,disabled-by-default-v8.runtime".p()),
            true,
            c"trace_config->IsCategoryGroupEnabled(\"v8,disabled-by-default-v8.runtime\") == true"
        );
        check_eq!(
            trace_config.is_category_group_enabled(c"v8_cpu_profile".p()),
            false,
            c"trace_config->IsCategoryGroupEnabled(\"v8_cpu_profile\") == false"
        );
        if !trace_config.is_null() {
            trace_config.destroy();
            rt::operator_delete(trace_config.cast::<rt::c_void>());
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTraceConfig".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 27), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestTraceConfigTest>(TestFactoryImpl::<PlatformTracingTestTestTraceConfigTest>::new_platform_tracing_test_test_trace_config_test())).0).release().cast())
    };
}

impl PlatformTracingTestTestTraceConfigTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_TRACE_CONFIG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceConfigTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestTraceConfigTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestTraceConfigTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestTraceConfigTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestTraceConfigTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestTraceConfigTest),
    pub setup: unsafe fn(*mut PlatformTracingTestTestTraceConfigTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_CONFIG_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestTraceConfigTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestTraceConfigTestVtable {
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

// Perfetto doesn't use TraceObject.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceObjectTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestTraceObjectTest, base: PlatformTracingTest);

impl PlatformTracingTestTestTraceObjectTest {
    pub unsafe fn test_body(&self) {
        rt::object!(trace_object = TraceObject::construct());
        let mut category_enabled_flag: u8 = 41;
        trace_object.initialize(
            b'X' as i8,
            category_enabled_flag.p(),
            c"Test.Trace".p(),
            c"Test.Scope".p(),
            42,
            123,
            0,
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            Ptr::null(),
            0,
            1729,
            4104,
        );
        check_eq!(b'X' as i8, trace_object.phase(), c"'X' == trace_object.phase()");
        check_eq!(
            category_enabled_flag,
            *trace_object.category_enabled_flag(),
            c"category_enabled_flag == *trace_object.category_enabled_flag()"
        );
        let _cmp = cmp_eq_impl_string_2(
            Ptr::to(&mut rt::scoped(string::with_value(c"Test.Trace".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(trace_object.name(), rt::zeroed!(allocator<i8>))).0),
        );
        rt::check!(_cmp, v8_fatal, c"std::string(\"Test.Trace\") == std::string(trace_object.name())");
        let _cmp = cmp_eq_impl_string_2(
            Ptr::to(&mut rt::scoped(string::with_value(c"Test.Scope".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(trace_object.scope(), rt::zeroed!(allocator<i8>))).0),
        );
        rt::check!(_cmp, v8_fatal, c"std::string(\"Test.Scope\") == std::string(trace_object.scope())");
        check_eq!(0, trace_object.duration(), c"0u == trace_object.duration()");
        check_eq!(0, trace_object.cpu_duration(), c"0u == trace_object.cpu_duration()");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_trace_object_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTraceObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 50)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 50), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 50), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestTraceObjectTest>(TestFactoryImpl::<PlatformTracingTestTestTraceObjectTest>::new_platform_tracing_test_test_trace_object_test())).0).release().cast())
    };
}

impl PlatformTracingTestTestTraceObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_VTABLE));
        // Perfetto doesn't use TraceObject.
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceObjectTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestTraceObjectTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestTraceObjectTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestTraceObjectTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestTraceObjectTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestTraceObjectTest),
    pub setup: unsafe fn(*mut PlatformTracingTestTestTraceObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestTraceObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestTraceObjectTestVtable {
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
pub struct ConvertableToTraceFormatMock {
    pub base: ConvertableToTraceFormat,
    pub value: i32,
}

rt::derives!(ConvertableToTraceFormatMock, base: ConvertableToTraceFormat);

impl ConvertableToTraceFormatMock {
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ConvertableToTraceFormatMockVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ConvertableToTraceFormat::destroy(self); }

    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        let mut this = Self { base: ConvertableToTraceFormat::new(), value };
        this.vptr = Ptr::new(rt::table!(CONVERTABLE_TO_TRACE_FORMAT_MOCK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn append_as_trace_format(&self, out: Ptr<string>) {
        rt::temp!(t, string);
        to_string(t.p().raw(), self.value);
        rt::object!(string, t_4 = add_str(c"[".p(), t.live()));
        rt::object!(string, t_3 = add_string(t_4, c",".p()));
        rt::temp!(t_5, string);
        rt::object!(
            string,
            t_2 = add_string_string(t_3, {
                to_string(t_5.p().raw(), self.value);
                t_5.live()
            })
        );
        rt::object!(string, t_6 = add_string(t_2, c"]".p()));
        out.add_assign(t_6);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatMockVtable {
    pub destroy: unsafe fn(*mut ConvertableToTraceFormatMock),
    pub delete: unsafe fn(*mut ConvertableToTraceFormatMock),
    pub append_as_trace_format: unsafe fn(*const ConvertableToTraceFormatMock, *mut string),
}

pub static CONVERTABLE_TO_TRACE_FORMAT_MOCK_VTABLE: rt::Const<(rt::VTable<ConvertableToTraceFormatMockVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConvertableToTraceFormatMockVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            append_as_trace_format: |p0, p1| unsafe { (*p0).append_as_trace_format(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceWriter {
    pub base: TraceWriter,
    pub events: vector<string, allocator<string>>,
}

rt::derives!(MockTraceWriter, base: TraceWriter);

impl MockTraceWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceWriter::new(), events: vector::new() };
        this.vptr = Ptr::new(rt::table!(MOCK_TRACE_WRITER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MOCK_TRACE_WRITER_VTABLE));
        self.events.destroy_2();
        TraceWriter::destroy(self);
    }

    #[inline]
    pub unsafe fn append_trace_event(&self, trace_event: Ptr<TraceObject>) {
        // TraceObject might not have been initialized.
        let name: Ptr<i8> =
            if !trace_event.name().is_null() { trace_event.name() } else { Ptr::new(rt::EMPTY.as_ptr()) };
        self.events.push_back(Ptr::to(&mut rt::scoped(string::with_value(name, rt::zeroed!(allocator<i8>))).0));
    }

    #[inline]
    pub unsafe fn flush(&self) {}

    #[inline]
    pub unsafe fn events(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new_copy_vector(self.events.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceWriterVtable {
    pub destroy: unsafe fn(*mut MockTraceWriter),
    pub delete: unsafe fn(*mut MockTraceWriter),
    pub append_trace_event: unsafe fn(*mut MockTraceWriter, *mut TraceObject),
    pub flush: unsafe fn(*mut MockTraceWriter),
}

pub static MOCK_TRACE_WRITER_VTABLE: rt::Const<(rt::VTable<MockTraceWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MockTraceWriterVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        append_trace_event: |p0, p1| unsafe { (*p0).append_trace_event(Ptr::new(p1)) },
        flush: |p0| unsafe { (*p0).flush() },
    },
},));

// Perfetto doesn't use the ring buffer.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceBufferRingBufferTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestTraceBufferRingBufferTest, base: PlatformTracingTest);

impl PlatformTracingTestTestTraceBufferRingBufferTest {
    pub unsafe fn test_body(&self) {
        // We should be able to add CHUNK_SIZE * 2 + 1 trace events.
        let handles_count = (TraceBufferChunk::CHUNK_SIZE * 2 + 1) as i32;
        let writer = rt::new_at(
            rt::operator_new(size_of::<MockTraceWriter>()).cast::<MockTraceWriter>(),
            MockTraceWriter::new(),
        );
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(2, writer.cast());
        rt::local!(names, [string; 129]);
        rt::construct_array(names.cast::<string>(), rt::len(names), |e_2| *e_2.m() = string::new());
        let _names = rt::guard(names);
        for i in 0..handles_count {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            names.cast::<string>().offset(i as isize).assign_move({
                to_string(t.p().raw(), i);
                add_str(t_2.p(), c"Test.EventNo".p(), t.live());
                t_2.live()
            });
        }
        rt::scoped!(vector<usize, allocator<usize>>, handles = vector::<usize, allocator<usize>>::with_n(handles_count as usize));
        let mut category_enabled_flag: u8 = 41;
        let mut i: usize = 0;
        while i < handles.size() {
            let mut trace_object = ring_buffer.cast::<TraceBufferRingBuffer>().add_trace_event(handles.index_mut(i));
            check_not_null!(trace_object, c"(trace_object) != nullptr");
            trace_object.initialize(
                b'X' as i8,
                category_enabled_flag.p(),
                names.cast::<string>().add(i).c_str(),
                c"Test.Scope".p(),
                42,
                123,
                0,
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                0,
                1729,
                4104,
            );
            trace_object = ring_buffer.cast::<TraceBufferRingBuffer>().get_event_by_handle(*handles.index_mut(i));
            check_not_null!(trace_object, c"(trace_object) != nullptr");
            check_eq!(b'X' as i8, trace_object.phase(), c"'X' == trace_object->phase()");
            let _cmp = cmp_eq_impl_string_2(
                names.cast::<string>().add(i),
                Ptr::to(&mut rt::scoped(string::with_value(trace_object.name(), rt::zeroed!(allocator<i8>))).0),
            );
            rt::check!(_cmp, v8_fatal, c"names[i] == std::string(trace_object->name())");
            check_eq!(
                category_enabled_flag,
                *trace_object.category_enabled_flag(),
                c"category_enabled_flag == *trace_object->category_enabled_flag()"
            );
            i += 1;
        }
        // We should only be able to retrieve the last CHUNK_SIZE + 1.
        for i in 0..TraceBufferChunk::CHUNK_SIZE {
            check_null!(
                ring_buffer.cast::<TraceBufferRingBuffer>().get_event_by_handle(*handles.index_mut(i)),
                c"(ring_buffer->GetEventByHandle(handles[i])) == nullptr"
            );
        }
        let mut i = TraceBufferChunk::CHUNK_SIZE;
        while i < handles.size() {
            let mut trace_object =
                ring_buffer.cast::<TraceBufferRingBuffer>().get_event_by_handle(*handles.index_mut(i));
            check_not_null!(trace_object, c"(trace_object) != nullptr");
            // The object properties should be correct.
            check_eq!(b'X' as i8, trace_object.phase(), c"'X' == trace_object->phase()");
            let _cmp = cmp_eq_impl_string_2(
                names.cast::<string>().add(i),
                Ptr::to(&mut rt::scoped(string::with_value(trace_object.name(), rt::zeroed!(allocator<i8>))).0),
            );
            rt::check!(_cmp, v8_fatal, c"names[i] == std::string(trace_object->name())");
            check_eq!(
                category_enabled_flag,
                *trace_object.category_enabled_flag(),
                c"category_enabled_flag == *trace_object->category_enabled_flag()"
            );
            i += 1;
        }
        // Check flush(), that the writer wrote the last CHUNK_SIZE  1 event names.
        ring_buffer.cast::<TraceBufferRingBuffer>().flush();
        rt::object!(vector<string, allocator<string>>, mut events = writer.events());
        check_eq!(
            TraceBufferChunk::CHUNK_SIZE + 1,
            events.size(),
            c"TraceBufferChunk::kChunkSize + 1 == events.size()"
        );
        for i in TraceBufferChunk::CHUNK_SIZE..handles.size() {
            let _cmp =
                cmp_eq_impl_string_2(names.cast::<string>().add(i), events.index_mut(i - TraceBufferChunk::CHUNK_SIZE));
            rt::check!(_cmp, v8_fatal, c"names[i] == events[i - TraceBufferChunk::kChunkSize]");
        }
        if !ring_buffer.is_null() {
            ring_buffer.delete();
        }
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_trace_buffer_ring_buffer_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTraceBufferRingBuffer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 97)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 97), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 97), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestTraceBufferRingBufferTest>(TestFactoryImpl::<PlatformTracingTestTestTraceBufferRingBufferTest>::new_platform_tracing_test_test_trace_buffer_ring_buffer_test())).0).release().cast())
    };
}

impl PlatformTracingTestTestTraceBufferRingBufferTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_VTABLE));
        // Perfetto doesn't use the ring buffer.
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceBufferRingBufferTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestTraceBufferRingBufferTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestTraceBufferRingBufferTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestTraceBufferRingBufferTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestTraceBufferRingBufferTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestTraceBufferRingBufferTest),
    pub setup: unsafe fn(*mut PlatformTracingTestTestTraceBufferRingBufferTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestTraceBufferRingBufferTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestTraceBufferRingBufferTestVtable {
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

// Perfetto has an internal JSON exporter.

pub unsafe fn populate_json_writer(writer: Ptr<TraceWriter>) {
    let old_platform = V8::get_current_platform();
    rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, default_platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
    V8::set_platform_for_testing(default_platform.get());
    rt::scoped!(unique_ptr<TracingController, default_delete<TracingController>>, tracing = make_unique_tracing_controller());
    let tracing_controller = tracing.get();
    default_platform.get().cast::<DefaultPlatform>().set_tracing_controller(unique_ptr::<
        v8_platform::TracingController,
        default_delete<v8_platform::TracingController>,
    >::from_unique_ptr(tracing.p()));
    let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer);
    tracing_controller.initialize(ring_buffer);
    let trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
    trace_config.add_included_category(c"v8-cat".p());
    tracing_controller.start_tracing(trace_config);
    rt::object!(trace_object = TraceObject::construct());
    trace_object.initialize_for_testing(
        b'X' as i8,
        tracing_controller.get_category_group_enabled(c"v8-cat".p()),
        c"Test0".p(),
        Ptr::null(),
        42,
        0x1234,
        0,
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        1 << 1,
        11,
        22,
        100,
        50,
        33,
        44,
    );
    writer.append_trace_event(trace_object);
    trace_object.initialize_for_testing(
        b'Y' as i8,
        tracing_controller.get_category_group_enabled(c"v8-cat".p()),
        c"Test1".p(),
        Ptr::null(),
        43,
        0x5678,
        0,
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        (1 << 7) | (1 << 8),
        55,
        66,
        110,
        55,
        77,
        88,
    );
    writer.append_trace_event(trace_object);
    tracing_controller.stop_tracing();
    V8::set_platform_for_testing(old_platform);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestJSONTraceWriterTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestJSONTraceWriterTest, base: PlatformTracingTest);

impl PlatformTracingTestTestJSONTraceWriterTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stream = ostringstream::construct());
        let writer = TraceWriter::create_json_trace_writer(stream.cast());
        populate_json_writer(writer);
        rt::object!(string, mut trace_str = stream.str());
        rt::scoped!(string, expected_trace_str = string::with_value(c"{\"traceEvents\":[{\"pid\":11,\"tid\":22,\"ts\":100,\"tts\":50,\"ph\":\"X\",\"cat\":\"v8-cat\",\"name\":\"Test0\",\"dur\":33,\"tdur\":44,\"id\":\"0x2a\",\"args\":{}},{\"pid\":55,\"tid\":66,\"ts\":110,\"tts\":55,\"ph\":\"Y\",\"cat\":\"v8-cat\",\"name\":\"Test1\",\"dur\":77,\"tdur\":88,\"bind_id\":\"0x5678\",\"flow_in\":true,\"flow_out\":true,\"args\":{}}]}".p(), rt::zeroed!(allocator<i8>)));
        let _cmp = cmp_eq_impl_string_2(expected_trace_str.p(), trace_str.p());
        rt::check!(_cmp, v8_fatal, c"expected_trace_str == trace_str");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_json_trace_writer_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSONTraceWriter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 183), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestJSONTraceWriterTest>(TestFactoryImpl::<PlatformTracingTestTestJSONTraceWriterTest>::new_platform_tracing_test_test_json_trace_writer_test())).0).release().cast())
    };
}

impl PlatformTracingTestTestJSONTraceWriterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestJSONTraceWriterTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterTest),
    pub setup: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestJSONTraceWriterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestJSONTraceWriterTestVtable {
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
pub struct PlatformTracingTestTestJSONTraceWriterWithCustomtagTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestJSONTraceWriterWithCustomtagTest, base: PlatformTracingTest);

impl PlatformTracingTestTestJSONTraceWriterWithCustomtagTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stream = ostringstream::construct());
        let writer = TraceWriter::create_json_trace_writer_with_tag(
            stream.cast(),
            Ptr::to(&mut rt::scoped(string::with_value(c"customTag".p(), rt::zeroed!(allocator<i8>))).0),
        );
        populate_json_writer(writer);
        rt::object!(string, mut trace_str = stream.str());
        rt::scoped!(string, expected_trace_str = string::with_value(c"{\"customTag\":[{\"pid\":11,\"tid\":22,\"ts\":100,\"tts\":50,\"ph\":\"X\",\"cat\":\"v8-cat\",\"name\":\"Test0\",\"dur\":33,\"tdur\":44,\"id\":\"0x2a\",\"args\":{}},{\"pid\":55,\"tid\":66,\"ts\":110,\"tts\":55,\"ph\":\"Y\",\"cat\":\"v8-cat\",\"name\":\"Test1\",\"dur\":77,\"tdur\":88,\"bind_id\":\"0x5678\",\"flow_in\":true,\"flow_out\":true,\"args\":{}}]}".p(), rt::zeroed!(allocator<i8>)));
        let _cmp = cmp_eq_impl_string_2(expected_trace_str.p(), trace_str.p());
        rt::check!(_cmp, v8_fatal, c"expected_trace_str == trace_str");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_json_trace_writer_with_customtag_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestJSONTraceWriterWithCustomtag".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 199), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestJSONTraceWriterWithCustomtagTest>(TestFactoryImpl::<PlatformTracingTestTestJSONTraceWriterWithCustomtagTest>::new_platform_tracing_test_test_json_trace_writer_with_customtag_test())).0).release().cast())
    };
}

impl PlatformTracingTestTestJSONTraceWriterWithCustomtagTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestJSONTraceWriterWithCustomtagTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterWithCustomtagTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterWithCustomtagTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterWithCustomtagTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterWithCustomtagTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterWithCustomtagTest),
    pub setup:
        unsafe fn(*mut PlatformTracingTestTestJSONTraceWriterWithCustomtagTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestJSONTraceWriterWithCustomtagTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestJSONTraceWriterWithCustomtagTestVtable {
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

pub unsafe fn get_json_strings(
    ret_: Ptr<vector<string, allocator<string>>>,
    str_: Ptr<string>,
    param: Ptr<string>,
    start_delim: Ptr<string>,
    end_delim: Ptr<string>,
) {
    let mut pos = str_.find(param, 0);
    while pos != usize::MAX {
        let start_pos = str_.find(start_delim, pos.wrapping_add(param.length()));
        let end_pos = str_.find(end_delim, start_pos.wrapping_add(1));
        check_ne!(start_pos, c"start_pos != std::string::npos");
        check_ne!(end_pos, c"end_pos != std::string::npos");
        {
            rt::object!(
                string,
                t = str_.substr(start_pos.wrapping_add(1), end_pos.wrapping_sub(start_pos).wrapping_sub(1))
            );
            ret_.push_back(t);
        }
        pos = str_.find(param, pos.wrapping_add(1));
    }
}

// With Perfetto the tracing controller doesn't observe events.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTracingControllerTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestTracingControllerTest, base: PlatformTracingTest);

impl PlatformTracingTestTestTracingControllerTest {
    pub unsafe fn test_body(&self) {
        let old_platform = V8::get_current_platform();
        rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, default_platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
        V8::set_platform_for_testing(default_platform.get());
        rt::scoped!(unique_ptr<TracingController, default_delete<TracingController>>, tracing = make_unique_tracing_controller());
        let tracing_controller = tracing.get();
        default_platform.get().cast::<DefaultPlatform>().set_tracing_controller(unique_ptr::<
            v8_platform::TracingController,
            default_delete<v8_platform::TracingController>,
        >::from_unique_ptr(tracing.p()));
        let writer = rt::new_at(
            rt::operator_new(size_of::<MockTraceWriter>()).cast::<MockTraceWriter>(),
            MockTraceWriter::new(),
        );
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer.cast());
        tracing_controller.initialize(ring_buffer);
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
        trace_config.add_included_category(c"v8".p());
        tracing_controller.start_tracing(trace_config);
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC251.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC251.p().raw(),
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
                c"v8.Test".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"v8.Test".p(), h);
        }
        // cat category is not included in default config
        let mut trace_event_unique_category_group_enabled_2 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC253.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_2.is_null() {
            trace_event_unique_category_group_enabled_2 =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"cat".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC253.p().raw(),
                trace_event_unique_category_group_enabled_2.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer_2 = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled_2,
                c"v8.Test2".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer_2.initialize(trace_event_unique_category_group_enabled_2, c"v8.Test2".p(), h);
        }
        let mut trace_event_unique_category_group_enabled_3 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC254.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_3.is_null() {
            trace_event_unique_category_group_enabled_3 =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC254.p().raw(),
                trace_event_unique_category_group_enabled_3.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer_3 = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled_3,
                c"v8.Test3".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer_3.initialize(trace_event_unique_category_group_enabled_3, c"v8.Test3".p(), h);
        }
        tracing_controller.stop_tracing();
        let _cmp: bool = {
            rt::temp!(t, vector<string, allocator<string>>);
            writer.events(t.p());
            2 == t.live().size()
        };
        rt::check!(_cmp, v8_fatal, c"2u == writer->events().size()");
        let _cmp: bool = {
            rt::scoped!(string, t = string::with_value(c"v8.Test".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(vector<string, allocator<string>>, t_2 = writer.events());
            cmp_eq_impl_string_2(t.p(), t_2.index_mut(0))
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"v8.Test\") == writer->events()[0]");
        let _cmp: bool = {
            rt::scoped!(string, t = string::with_value(c"v8.Test3".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(vector<string, allocator<string>>, t_2 = writer.events());
            cmp_eq_impl_string_2(t.p(), t_2.index_mut(1))
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"v8.Test3\") == writer->events()[1]");
        V8::set_platform_for_testing(old_platform);
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_tracing_controller_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingController".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 232)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 232), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 232), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestTracingControllerTest>(TestFactoryImpl::<PlatformTracingTestTestTracingControllerTest>::new_platform_tracing_test_test_tracing_controller_test())).0).release().cast())
    };
}

pub static TRACE_EVENT_UNIQUE_ATOMIC251: rt::Global<isize> = rt::Global::new(0);

/// cat category is not included in default config
pub static TRACE_EVENT_UNIQUE_ATOMIC253: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC254: rt::Global<isize> = rt::Global::new(0);

impl PlatformTracingTestTestTracingControllerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_VTABLE));
        // With Perfetto the tracing controller doesn't observe events.
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTracingControllerTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestTracingControllerTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestTracingControllerTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestTracingControllerTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestTracingControllerTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestTracingControllerTest),
    pub setup: unsafe fn(*mut PlatformTracingTestTestTracingControllerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestTracingControllerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestTracingControllerTestVtable {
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
pub struct PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest, base: PlatformTracingTest);

impl PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(stream = ostringstream::construct());
        rt::object!(perfetto_stream = ostringstream::construct());
        let mut aa: usize = 11;
        let bb: u32 = 22;
        let cc: u16 = 33;
        let dd: u8 = 44;
        let ee: isize = -55;
        let ff: i32 = -66;
        let gg: i16 = -77;
        let hh: i8 = -88;
        let ii1 = true;
        let ii2 = false;
        let jj1: f64 = 99.0;
        let jj2: f64 = 1e100;
        let jj3: f64 = f64::NAN;
        let jj4: f64 = f64::INFINITY;
        let jj5: f64 = -f64::INFINITY;
        let kk = aa.p().cast::<rt::c_void>();
        let mut ll = c"100".p();
        rt::scoped!(string, mm = string::with_value(c"INIT".p(), rt::zeroed!(allocator<i8>)));
        rt::scoped!(string, mmm = string::with_value(c"\"INIT\"".p(), rt::zeroed!(allocator<i8>)));
        // Create a scope for the tracing controller to terminate the trace writer.
        {
            let old_platform = V8::get_current_platform();
            rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, default_platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
            V8::set_platform_for_testing(default_platform.get());
            rt::scoped!(unique_ptr<TracingController, default_delete<TracingController>>, tracing = make_unique_tracing_controller());
            let tracing_controller = tracing.get();
            default_platform.get().cast::<DefaultPlatform>().set_tracing_controller(unique_ptr::<
                v8_platform::TracingController,
                default_delete<v8_platform::TracingController>,
            >::from_unique_ptr(
                tracing.p()
            ));
            let writer = TraceWriter::create_json_trace_writer(stream.cast());
            let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer);
            tracing_controller.initialize(ring_buffer);
            let trace_config =
                rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
            trace_config.add_included_category(c"v8".p());
            tracing_controller.start_tracing(trace_config);
            {
                let mut trace_event_unique_category_group_enabled =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC308.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled.is_null() {
                    trace_event_unique_category_group_enabled =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC308.p().raw(),
                        trace_event_unique_category_group_enabled.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled,
                        c"v8.Test.aa".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"aa".p(),
                        aa,
                    );
                    trace_event_unique_tracer.initialize(
                        trace_event_unique_category_group_enabled,
                        c"v8.Test.aa".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_2 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC309.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_2.is_null() {
                    trace_event_unique_category_group_enabled_2 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC309.p().raw(),
                        trace_event_unique_category_group_enabled_2.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_2 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_2,
                        c"v8.Test.bb".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"bb".p(),
                        bb,
                    );
                    trace_event_unique_tracer_2.initialize(
                        trace_event_unique_category_group_enabled_2,
                        c"v8.Test.bb".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_3 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC310.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_3.is_null() {
                    trace_event_unique_category_group_enabled_3 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC310.p().raw(),
                        trace_event_unique_category_group_enabled_3.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_3 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_3,
                        c"v8.Test.cc".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"cc".p(),
                        cc,
                    );
                    trace_event_unique_tracer_3.initialize(
                        trace_event_unique_category_group_enabled_3,
                        c"v8.Test.cc".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_4 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC311.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_4.is_null() {
                    trace_event_unique_category_group_enabled_4 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC311.p().raw(),
                        trace_event_unique_category_group_enabled_4.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_4 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_4.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_4,
                        c"v8.Test.dd".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"dd".p(),
                        dd,
                    );
                    trace_event_unique_tracer_4.initialize(
                        trace_event_unique_category_group_enabled_4,
                        c"v8.Test.dd".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_5 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC312.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_5.is_null() {
                    trace_event_unique_category_group_enabled_5 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC312.p().raw(),
                        trace_event_unique_category_group_enabled_5.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_5 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_5.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_5,
                        c"v8.Test.ee".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ee".p(),
                        ee,
                    );
                    trace_event_unique_tracer_5.initialize(
                        trace_event_unique_category_group_enabled_5,
                        c"v8.Test.ee".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_6 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC313.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_6.is_null() {
                    trace_event_unique_category_group_enabled_6 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC313.p().raw(),
                        trace_event_unique_category_group_enabled_6.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_6 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_6.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_6,
                        c"v8.Test.ff".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ff".p(),
                        ff,
                    );
                    trace_event_unique_tracer_6.initialize(
                        trace_event_unique_category_group_enabled_6,
                        c"v8.Test.ff".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_7 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC314.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_7.is_null() {
                    trace_event_unique_category_group_enabled_7 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC314.p().raw(),
                        trace_event_unique_category_group_enabled_7.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_7 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_7.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_7,
                        c"v8.Test.gg".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"gg".p(),
                        gg,
                    );
                    trace_event_unique_tracer_7.initialize(
                        trace_event_unique_category_group_enabled_7,
                        c"v8.Test.gg".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_8 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC315.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_8.is_null() {
                    trace_event_unique_category_group_enabled_8 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC315.p().raw(),
                        trace_event_unique_category_group_enabled_8.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_8 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_8.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_8,
                        c"v8.Test.hh".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"hh".p(),
                        hh,
                    );
                    trace_event_unique_tracer_8.initialize(
                        trace_event_unique_category_group_enabled_8,
                        c"v8.Test.hh".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_9 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC316.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_9.is_null() {
                    trace_event_unique_category_group_enabled_9 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC316.p().raw(),
                        trace_event_unique_category_group_enabled_9.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_9 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_9.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_9,
                        c"v8.Test.ii".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ii1".p(),
                        ii1,
                    );
                    trace_event_unique_tracer_9.initialize(
                        trace_event_unique_category_group_enabled_9,
                        c"v8.Test.ii".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_10 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC317.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_10.is_null() {
                    trace_event_unique_category_group_enabled_10 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC317.p().raw(),
                        trace_event_unique_category_group_enabled_10.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_10 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_10.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_10,
                        c"v8.Test.ii".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ii2".p(),
                        ii2,
                    );
                    trace_event_unique_tracer_10.initialize(
                        trace_event_unique_category_group_enabled_10,
                        c"v8.Test.ii".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_11 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC318.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_11.is_null() {
                    trace_event_unique_category_group_enabled_11 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC318.p().raw(),
                        trace_event_unique_category_group_enabled_11.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_11 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_11.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_11,
                        c"v8.Test.jj1".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj1".p(),
                        jj1,
                    );
                    trace_event_unique_tracer_11.initialize(
                        trace_event_unique_category_group_enabled_11,
                        c"v8.Test.jj1".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_12 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC319.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_12.is_null() {
                    trace_event_unique_category_group_enabled_12 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC319.p().raw(),
                        trace_event_unique_category_group_enabled_12.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_12 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_12.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_12,
                        c"v8.Test.jj2".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj2".p(),
                        jj2,
                    );
                    trace_event_unique_tracer_12.initialize(
                        trace_event_unique_category_group_enabled_12,
                        c"v8.Test.jj2".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_13 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC320.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_13.is_null() {
                    trace_event_unique_category_group_enabled_13 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC320.p().raw(),
                        trace_event_unique_category_group_enabled_13.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_13 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_13.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_13,
                        c"v8.Test.jj3".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj3".p(),
                        jj3,
                    );
                    trace_event_unique_tracer_13.initialize(
                        trace_event_unique_category_group_enabled_13,
                        c"v8.Test.jj3".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_14 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC321.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_14.is_null() {
                    trace_event_unique_category_group_enabled_14 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC321.p().raw(),
                        trace_event_unique_category_group_enabled_14.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_14 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_14.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_14,
                        c"v8.Test.jj4".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj4".p(),
                        jj4,
                    );
                    trace_event_unique_tracer_14.initialize(
                        trace_event_unique_category_group_enabled_14,
                        c"v8.Test.jj4".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_15 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC322.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_15.is_null() {
                    trace_event_unique_category_group_enabled_15 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC322.p().raw(),
                        trace_event_unique_category_group_enabled_15.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_15 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_15.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_15,
                        c"v8.Test.jj5".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj5".p(),
                        jj5,
                    );
                    trace_event_unique_tracer_15.initialize(
                        trace_event_unique_category_group_enabled_15,
                        c"v8.Test.jj5".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_16 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC323.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_16.is_null() {
                    trace_event_unique_category_group_enabled_16 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC323.p().raw(),
                        trace_event_unique_category_group_enabled_16.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_16 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_16.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_16,
                        c"v8.Test.kk".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"kk".p(),
                        kk,
                    );
                    trace_event_unique_tracer_16.initialize(
                        trace_event_unique_category_group_enabled_16,
                        c"v8.Test.kk".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_17 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC324.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_17.is_null() {
                    trace_event_unique_category_group_enabled_17 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC324.p().raw(),
                        trace_event_unique_category_group_enabled_17.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_17 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_17.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_17,
                        c"v8.Test.ll".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ll".p(),
                        ll,
                    );
                    trace_event_unique_tracer_17.initialize(
                        trace_event_unique_category_group_enabled_17,
                        c"v8.Test.ll".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_18 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC325.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_18.is_null() {
                    trace_event_unique_category_group_enabled_18 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC325.p().raw(),
                        trace_event_unique_category_group_enabled_18.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_18 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_18.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2::<Ptr<TraceStringWithCopy>>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_18,
                        c"v8.Test.mm".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"mm".p(),
                        Ptr::to(&mut TraceStringWithCopy::new(mmm.c_str())),
                    );
                    trace_event_unique_tracer_18.initialize(
                        trace_event_unique_category_group_enabled_18,
                        c"v8.Test.mm".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_19 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC327.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_19.is_null() {
                    trace_event_unique_category_group_enabled_19 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC327.p().raw(),
                        trace_event_unique_category_group_enabled_19.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_19 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_19.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_usize(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_19,
                        c"v8.Test2.1".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"aa".p(),
                        aa,
                        c"ll".p(),
                        ll.p(),
                    );
                    trace_event_unique_tracer_19.initialize(
                        trace_event_unique_category_group_enabled_19,
                        c"v8.Test2.1".p(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_20 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC329.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_20.is_null() {
                    trace_event_unique_category_group_enabled_20 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC329.p().raw(),
                        trace_event_unique_category_group_enabled_20.raw() as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_20 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_20.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_trace_string_with_copy(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_20,
                        c"v8.Test2.2".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"mm1".p(),
                        Ptr::to(&mut TraceStringWithCopy::new(mm.c_str())),
                        c"mm2".p(),
                        Ptr::to(&mut TraceStringWithCopy::new(mmm.c_str())),
                    );
                    trace_event_unique_tracer_20.initialize(
                        trace_event_unique_category_group_enabled_20,
                        c"v8.Test2.2".p(),
                        h,
                    );
                }
                // Check copies are correct.
                let mut trace_event_unique_category_group_enabled_21 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC332.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_21.is_null() {
                    trace_event_unique_category_group_enabled_21 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC332.p().raw(),
                        trace_event_unique_category_group_enabled_21.raw() as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_21.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_21,
                        mm.c_str(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        (1 << 0) | (2 << 2),
                    );
                }
                let mut trace_event_unique_category_group_enabled_22 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC334.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_22.is_null() {
                    trace_event_unique_category_group_enabled_22 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC334.p().raw(),
                        trace_event_unique_category_group_enabled_22.raw() as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_22.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event_str(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_22,
                        mm.c_str(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        (1 << 0) | (2 << 2),
                        c"mm1".p(),
                        mm.c_str(),
                        c"mm2".p(),
                        Ptr::to(&mut mmm.c_str()),
                    );
                }
                mm.assign_str_2(c"CHANGED".p());
                mmm.assign_str_2(c"CHANGED".p());
                let mut trace_event_unique_category_group_enabled_23 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC339.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_23.is_null() {
                    trace_event_unique_category_group_enabled_23 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC339.p().raw(),
                        trace_event_unique_category_group_enabled_23.raw() as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_23.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event_with_arg1_name_3::<_, ConvertableToTraceFormat>(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_23,
                        c"v8.Test".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0 | (2 << 2),
                        c"a1".p(),
                        rt::new_at(
                            rt::operator_new(size_of::<ConvertableToTraceFormatMock>())
                                .cast::<ConvertableToTraceFormatMock>(),
                            ConvertableToTraceFormatMock::new(42),
                        ),
                    );
                }
                rt::scoped!(unique_ptr<ConvertableToTraceFormatMock, default_delete<ConvertableToTraceFormatMock>>, trace_event_arg = unique_ptr::<ConvertableToTraceFormatMock, default_delete<ConvertableToTraceFormatMock>>::with_ptr(rt::new_at(rt::operator_new(size_of::<ConvertableToTraceFormatMock>()).cast::<ConvertableToTraceFormatMock>(), ConvertableToTraceFormatMock::new(42))));
                let mut trace_event_unique_category_group_enabled_24 =
                    Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC344.p().raw()) as usize as *mut u8);
                if trace_event_unique_category_group_enabled_24.is_null() {
                    trace_event_unique_category_group_enabled_24 =
                        TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC344.p().raw(),
                        trace_event_unique_category_group_enabled_24.raw() as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_24.raw() as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event_convertable_to_trace_format_mock(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_24,
                        c"v8.Test".p(),
                        Ptr::null(),
                        NO_ID,
                        NO_ID,
                        0 | (2 << 2),
                        c"a1".p(),
                        trace_event_arg.p(),
                        c"a2".p(),
                        Ptr::to(&mut rt::new_at(
                            rt::operator_new(size_of::<ConvertableToTraceFormatMock>())
                                .cast::<ConvertableToTraceFormatMock>(),
                            ConvertableToTraceFormatMock::new(123),
                        )),
                    );
                }
            }
            tracing_controller.stop_tracing();
            V8::set_platform_for_testing(old_platform);
        }
        rt::object!(string, mut trace_str = stream.str());
        rt::scoped!(vector<string, allocator<string>>, all_args = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, all_names = vector::<string, allocator<string>>::new());
        rt::scoped!(vector<string, allocator<string>>, all_cats = vector::<string, allocator<string>>::new());
        get_json_strings(
            all_args.p(),
            trace_str.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"args\"".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"{".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"}".p(), rt::zeroed!(allocator<i8>))).0),
        );
        get_json_strings(
            all_names.p(),
            trace_str.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"name\"".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"".p(), rt::zeroed!(allocator<i8>))).0),
        );
        get_json_strings(
            all_cats.p(),
            trace_str.p(),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"cat\"".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"".p(), rt::zeroed!(allocator<i8>))).0),
            Ptr::to(&mut rt::scoped(string::with_value(c"\"".p(), rt::zeroed!(allocator<i8>))).0),
        );
        check_eq!(all_args.size(), 24, c"all_args.size() == 24u");
        check_eq_2!(all_args, 0, c"\"aa\":11", c"all_args[0] == \"\\\"aa\\\":11\"");
        check_eq_2!(all_args, 1, c"\"bb\":22", c"all_args[1] == \"\\\"bb\\\":22\"");
        check_eq_2!(all_args, 2, c"\"cc\":33", c"all_args[2] == \"\\\"cc\\\":33\"");
        check_eq_2!(all_args, 3, c"\"dd\":44", c"all_args[3] == \"\\\"dd\\\":44\"");
        check_eq_2!(all_args, 4, c"\"ee\":-55", c"all_args[4] == \"\\\"ee\\\":-55\"");
        check_eq_2!(all_args, 5, c"\"ff\":-66", c"all_args[5] == \"\\\"ff\\\":-66\"");
        check_eq_2!(all_args, 6, c"\"gg\":-77", c"all_args[6] == \"\\\"gg\\\":-77\"");
        check_eq_2!(all_args, 7, c"\"hh\":-88", c"all_args[7] == \"\\\"hh\\\":-88\"");
        check_eq_2!(all_args, 8, c"\"ii1\":true", c"all_args[8] == \"\\\"ii1\\\":true\"");
        check_eq_2!(all_args, 9, c"\"ii2\":false", c"all_args[9] == \"\\\"ii2\\\":false\"");
        check_eq_2!(all_args, 10, c"\"jj1\":99.0", c"all_args[10] == \"\\\"jj1\\\":99.0\"");
        check_eq_2!(all_args, 11, c"\"jj2\":1e+100", c"all_args[11] == \"\\\"jj2\\\":1e+100\"");
        check_eq_2!(all_args, 12, c"\"jj3\":\"NaN\"", c"all_args[12] == \"\\\"jj3\\\":\\\"NaN\\\"\"");
        check_eq_2!(all_args, 13, c"\"jj4\":\"Infinity\"", c"all_args[13] == \"\\\"jj4\\\":\\\"Infinity\\\"\"");
        check_eq_2!(all_args, 14, c"\"jj5\":\"-Infinity\"", c"all_args[14] == \"\\\"jj5\\\":\\\"-Infinity\\\"\"");
        rt::object!(pointer_stream = ostringstream::construct());
        print_str(print_str(pointer_stream.cast(), c"\"kk\":\"".p()).shl_void(aa.p().cast()), c"\"".p());
        let _cmp: bool = {
            let a = all_args.index_mut(15);
            rt::object!(string, t = pointer_stream.str());
            cmp_eq_impl_string_2(a, t)
        };
        rt::check!(_cmp, v8_fatal, c"all_args[15] == pointer_stream.str()");
        check_eq_2!(all_args, 16, c"\"ll\":\"100\"", c"all_args[16] == \"\\\"ll\\\":\\\"100\\\"\"");
        check_eq_2!(
            all_args,
            17,
            c"\"mm\":\"\\\"INIT\\\"\"",
            c"all_args[17] == \"\\\"mm\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        let _cmp = logging::cmp_eq_impl_string_2(all_names.index_mut(18), c"v8.Test2.1".p());
        rt::check!(_cmp, v8_fatal, c"all_names[18] == \"v8.Test2.1\"");
        check_eq_2!(
            all_args,
            18,
            c"\"aa\":11,\"ll\":\"100\"",
            c"all_args[18] == \"\\\"aa\\\":11,\\\"ll\\\":\\\"100\\\"\""
        );
        check_eq_2!(
            all_args,
            19,
            c"\"mm1\":\"INIT\",\"mm2\":\"\\\"INIT\\\"\"",
            c"all_args[19] == \"\\\"mm1\\\":\\\"INIT\\\",\\\"mm2\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        let _cmp = logging::cmp_eq_impl_string_2(all_names.index_mut(20), c"INIT".p());
        rt::check!(_cmp, v8_fatal, c"all_names[20] == \"INIT\"");
        let _cmp = logging::cmp_eq_impl_string_2(all_names.index_mut(21), c"INIT".p());
        rt::check!(_cmp, v8_fatal, c"all_names[21] == \"INIT\"");
        check_eq_2!(
            all_args,
            21,
            c"\"mm1\":\"INIT\",\"mm2\":\"\\\"INIT\\\"\"",
            c"all_args[21] == \"\\\"mm1\\\":\\\"INIT\\\",\\\"mm2\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        check_eq_2!(all_args, 22, c"\"a1\":[42,42]", c"all_args[22] == \"\\\"a1\\\":[42,42]\"");
        check_eq_2!(
            all_args,
            23,
            c"\"a1\":[42,42],\"a2\":[123,123]",
            c"all_args[23] == \"\\\"a1\\\":[42,42],\\\"a2\\\":[123,123]\""
        );
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_tracing_controller_multiple_args_and_copy_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TestTracingControllerMultipleArgsAndCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 264), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest>(TestFactoryImpl::<PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest>::new_platform_tracing_test_test_tracing_controller_multiple_args_and_copy_test())).0).release().cast())
    };
}

pub static TRACE_EVENT_UNIQUE_ATOMIC308: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC309: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC310: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC311: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC312: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC313: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC314: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC315: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC316: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC317: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC318: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC319: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC320: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC321: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC322: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC323: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC324: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC325: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC327: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC329: rt::Global<isize> = rt::Global::new(0);

/// Check copies are correct.
pub static TRACE_EVENT_UNIQUE_ATOMIC332: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC334: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC339: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC344: rt::Global<isize> = rt::Global::new(0);

impl PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest),
    pub setup: unsafe fn(
        *mut PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTestVtable {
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

// In Perfetto build there are no TracingObservers. Instead the code relies on
// TrackEventSessionObserver to track tracing sessions, which is tested
// upstream.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserverImpl {
    pub base: TraceStateObserver,
    pub enabled_count: i32,
    pub disabled_count: i32,
}

rt::derives!(TraceStateObserverImpl, base: TraceStateObserver);

impl TraceStateObserverImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceStateObserver::new(), enabled_count: 0, disabled_count: 0 };
        this.vptr = Ptr::new(rt::table!(TRACE_STATE_OBSERVER_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { TraceStateObserver::destroy(self); }

    #[inline]
    pub unsafe fn on_trace_enabled(&self) { self.m().enabled_count = self.enabled_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn on_trace_disabled(&self) { self.m().disabled_count = self.disabled_count.wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserverImplVtable {
    pub destroy: unsafe fn(*mut TraceStateObserverImpl),
    pub delete: unsafe fn(*mut TraceStateObserverImpl),
    pub on_trace_enabled: unsafe fn(*mut TraceStateObserverImpl),
    pub on_trace_disabled: unsafe fn(*mut TraceStateObserverImpl),
}

pub static TRACE_STATE_OBSERVER_IMPL_VTABLE: rt::Const<(rt::VTable<TraceStateObserverImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TraceStateObserverImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_trace_enabled: |p0| unsafe { (*p0).on_trace_enabled() },
            on_trace_disabled: |p0| unsafe { (*p0).on_trace_disabled() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTracingObserversTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestTracingObserversTest, base: PlatformTracingTest);

impl PlatformTracingTestTracingObserversTest {
    pub unsafe fn test_body(&self) {
        let old_platform = V8::get_current_platform();
        rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, default_platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
        V8::set_platform_for_testing(default_platform.get());
        rt::scoped!(unique_ptr<TracingController, default_delete<TracingController>>, tracing = make_unique_tracing_controller());
        let tracing_controller = tracing.get();
        default_platform.get().cast::<DefaultPlatform>().set_tracing_controller(unique_ptr::<
            v8_platform::TracingController,
            default_delete<v8_platform::TracingController>,
        >::from_unique_ptr(tracing.p()));
        let writer = rt::new_at(
            rt::operator_new(size_of::<MockTraceWriter>()).cast::<MockTraceWriter>(),
            MockTraceWriter::new(),
        );
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer.cast());
        tracing_controller.initialize(ring_buffer);
        let mut trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
        trace_config.add_included_category(c"v8".p());
        let mut observer = TraceStateObserverImpl::new();
        tracing_controller.add_trace_state_observer(observer.p().cast());
        check_eq!(0, observer.enabled_count, c"0 == observer.enabled_count");
        check_eq!(0, observer.disabled_count, c"0 == observer.disabled_count");
        tracing_controller.start_tracing(trace_config);
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(0, observer.disabled_count, c"0 == observer.disabled_count");
        let mut observer2 = TraceStateObserverImpl::new();
        tracing_controller.add_trace_state_observer(observer2.p().cast());
        check_eq!(1, observer2.enabled_count, c"1 == observer2.enabled_count");
        check_eq!(0, observer2.disabled_count, c"0 == observer2.disabled_count");
        tracing_controller.remove_trace_state_observer(observer2.p().cast());
        check_eq!(1, observer2.enabled_count, c"1 == observer2.enabled_count");
        check_eq!(0, observer2.disabled_count, c"0 == observer2.disabled_count");
        tracing_controller.stop_tracing();
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(1, observer.disabled_count, c"1 == observer.disabled_count");
        check_eq!(1, observer2.enabled_count, c"1 == observer2.enabled_count");
        check_eq!(0, observer2.disabled_count, c"0 == observer2.disabled_count");
        tracing_controller.remove_trace_state_observer(observer.p().cast());
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(1, observer.disabled_count, c"1 == observer.disabled_count");
        trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
        tracing_controller.start_tracing(trace_config);
        tracing_controller.stop_tracing();
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(1, observer.disabled_count, c"1 == observer.disabled_count");
        V8::set_platform_for_testing(old_platform);
    }
}

pub static PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_tracing_observers_test_test_info() {
    *PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracingObservers".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 410)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 410), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 410), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestTracingObserversTest>(TestFactoryImpl::<PlatformTracingTestTracingObserversTest>::new_platform_tracing_test_tracing_observers_test())).0).release().cast())
    };
}

impl PlatformTracingTestTracingObserversTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTracingObserversTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestTracingObserversTest),
    pub delete: unsafe fn(*mut PlatformTracingTestTracingObserversTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestTracingObserversTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestTracingObserversTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestTracingObserversTest),
    pub setup: unsafe fn(*mut PlatformTracingTestTracingObserversTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestTracingObserversTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestTracingObserversTestVtable {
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

// With Perfetto the tracing controller doesn't observe events.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWritingThread {
    pub base: Thread,
    pub stopped: AtomicBool,
    pub tracing_controller: Ptr<TracingController>,
}

rt::derives!(TraceWritingThread, base: Thread);

impl TraceWritingThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, tracing_controller: Ptr<TracingController>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"TraceWritingThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(TRACE_WRITING_THREAD_VTABLE));
        self.m().stopped = AtomicBool::from_value(false);
        self.m().tracing_controller = tracing_controller;
    }

    #[inline]
    pub unsafe fn run(&self) {
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.stopped, MEMORY_ORDER_SEQ_CST) {
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC485.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                trace_event_unique_category_group_enabled =
                    TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC485.p().raw(),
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
                    c"v8.Test".p(),
                    Ptr::null(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"v8.Test".p(), h);
            }
            self.tracing_controller.add_trace_event(
                b'A' as i8,
                Ptr::null(),
                c"v8".p(),
                Ptr::new(rt::EMPTY.as_ptr()),
                1,
                1,
                0,
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                0,
            );
            self.tracing_controller.add_trace_event_with_timestamp(
                b'A' as i8,
                Ptr::null(),
                c"v8".p(),
                Ptr::new(rt::EMPTY.as_ptr()),
                1,
                1,
                0,
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                Ptr::null(),
                0,
                0,
            );
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC485: rt::Global<isize> = rt::Global::new(0);

impl TraceWritingThread {
    #[inline]
    pub unsafe fn stop(&self) {
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.stopped, true, MEMORY_ORDER_SEQ_CST);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWritingThreadVtable {
    pub destroy: unsafe fn(*mut TraceWritingThread),
    pub delete: unsafe fn(*mut TraceWritingThread),
    pub run: unsafe fn(*mut TraceWritingThread),
    pub notify_started_and_dispatch: unsafe fn(*mut TraceWritingThread),
    pub dispatch: unsafe fn(*mut TraceWritingThread),
}

impl rt::Destroy for TraceWritingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceWritingThread) { TraceWritingThread::destroy(&*this) }
}

pub static TRACE_WRITING_THREAD_VTABLE: rt::Const<(rt::VTable<TraceWritingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TraceWritingThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestAddTraceEventMultiThreadedTest {
    pub base: PlatformTracingTest,
}

rt::derives!(PlatformTracingTestAddTraceEventMultiThreadedTest, base: PlatformTracingTest);

impl PlatformTracingTestAddTraceEventMultiThreadedTest {
    pub unsafe fn test_body(&self) {
        let old_platform = V8::get_current_platform();
        rt::scoped!(unique_ptr<Platform, default_delete<Platform>>, default_platform = new_default_platform(0, IdleTaskSupport::Disabled, InProcessStackDumping::Disabled, unique_ptr::new(), PriorityMode::DontApply));
        V8::set_platform_for_testing(default_platform.get());
        rt::scoped!(unique_ptr<TracingController, default_delete<TracingController>>, tracing = make_unique_tracing_controller());
        let tracing_controller = tracing.get();
        default_platform.get().cast::<DefaultPlatform>().set_tracing_controller(unique_ptr::<
            v8_platform::TracingController,
            default_delete<v8_platform::TracingController>,
        >::from_unique_ptr(tracing.p()));
        let writer = rt::new_at(
            rt::operator_new(size_of::<MockTraceWriter>()).cast::<MockTraceWriter>(),
            MockTraceWriter::new(),
        );
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer.cast());
        tracing_controller.initialize(ring_buffer);
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()).cast::<TraceConfig>(), TraceConfig::new());
        trace_config.add_included_category(c"v8".p());
        tracing_controller.start_tracing(trace_config);
        rt::object!(thread = TraceWritingThread::construct(tracing_controller));
        thread.start_synchronously();
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC522.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC522.p().raw(),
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
                c"v8.Test2".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(trace_event_unique_category_group_enabled, c"v8.Test2".p(), h);
        }
        let mut trace_event_unique_category_group_enabled_2 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC523.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_2.is_null() {
            trace_event_unique_category_group_enabled_2 =
                TraceEventHelper::get_tracing_controller().dyn_get_category_group_enabled(c"v8".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC523.p().raw(),
                trace_event_unique_category_group_enabled_2.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer_2 = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled_2,
                c"v8.Test2".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer_2.initialize(trace_event_unique_category_group_enabled_2, c"v8.Test2".p(), h);
        }
        OS::sleep(TimeDelta::from_milliseconds(10));
        tracing_controller.stop_tracing();
        thread.stop();
        thread.join();
        V8::set_platform_for_testing(old_platform);
    }
}

pub static PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_add_trace_event_multi_threaded_test_test_info() {
    *PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PlatformTracingTest".p(), rt::zeroed!(allocator<i8>))).0), c"AddTraceEventMultiThreaded".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 501)).0), get_type_id_platform_tracing_test(), SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 501), SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(c"../../test/unittests/libplatform/tracing-unittest.cc".p(), 501), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPlatformTracingTestAddTraceEventMultiThreadedTest>(TestFactoryImpl::<PlatformTracingTestAddTraceEventMultiThreadedTest>::new_platform_tracing_test_add_trace_event_multi_threaded_test())).0).release().cast())
    };
}

pub static TRACE_EVENT_UNIQUE_ATOMIC522: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC523: rt::Global<isize> = rt::Global::new(0);

impl PlatformTracingTestAddTraceEventMultiThreadedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        PlatformTracingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { PlatformTracingTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestAddTraceEventMultiThreadedTestVtable {
    pub destroy: unsafe fn(*mut PlatformTracingTestAddTraceEventMultiThreadedTest),
    pub delete: unsafe fn(*mut PlatformTracingTestAddTraceEventMultiThreadedTest),
    pub set_up: unsafe fn(*mut PlatformTracingTestAddTraceEventMultiThreadedTest),
    pub tear_down: unsafe fn(*mut PlatformTracingTestAddTraceEventMultiThreadedTest),
    pub test_body: unsafe fn(*mut PlatformTracingTestAddTraceEventMultiThreadedTest),
    pub setup: unsafe fn(*mut PlatformTracingTestAddTraceEventMultiThreadedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTestAddTraceEventMultiThreadedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PlatformTracingTestAddTraceEventMultiThreadedTestVtable {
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
