// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/tracing-unittest.cc

use crate::include::libplatform::libplatform::{IdleTaskSupport, InProcessStackDumping, PriorityMode};
use crate::include::libplatform::v8_tracing::{
    TraceBuffer, TraceBufferChunk, TraceBufferVtable, TraceConfig, TraceObject, TraceWriter, TraceWriterVtable,
    TracingController,
};
use crate::include::v8_platform::{ConvertableToTraceFormat, TraceStateObserver, TracingControllerVtable};
use crate::lib::atomic::{AtomicBaseBool, MEMORY_ORDER_SEQ_CST, atomic};
use crate::lib::memory::{
    UniquePtrConvertableToTraceFormat, UniquePtrConvertableToTraceFormatMock, UniquePtrPlatform,
    UniquePtrPlatformTracingTestAddTraceEventMultiThreadedTest, UniquePtrPlatformTracingTestTestJSONTraceWriterTest,
    UniquePtrPlatformTracingTestTestJSONTraceWriterWithCustomtagTest,
    UniquePtrPlatformTracingTestTestTraceBufferRingBufferTest, UniquePtrPlatformTracingTestTestTraceConfigTest,
    UniquePtrPlatformTracingTestTestTraceObjectTest,
    UniquePtrPlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest,
    UniquePtrPlatformTracingTestTestTracingControllerTest, UniquePtrPlatformTracingTestTracingObserversTest,
    UniquePtrTracingController, UniquePtrTracingController_2, allocator, make_unique, make_unique_2,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{add_move_move, add_move_str, add_str_move, basic_string};
use crate::lib::vector::{VectorElementOfImplCorpusTypeAllocator, VectorStringAllocator};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::logging::{
    check_eq, check_eq_3, check_eq_4, check_ne_2, check_not_null, check_null, cmp_eq_impl_2, cmp_eq_impl_usize,
    v8_fatal,
};
use crate::src::base::platform::platform::{OS, Thread, ThreadOptions};
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::base::logging::{cmp_eq_impl_i8, cmp_eq_impl_u32};
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::{DefaultPlatform, new_default_platform};
use crate::src::libplatform::tracing::trace_buffer::TraceBufferRingBuffer;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS, NO_ID,
    ScopedTracer, TraceEventHelper, TraceStringWithCopy, add_trace_event, add_trace_event_with_arg1_name,
    add_trace_event_with_arg1_name_2, add_trace_event_with_arg1_name_ref,
};
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::tracing::trace_event;
use crate::test_::unittests::copies::src::tracing::trace_event::{
    add_trace_event_arg1_val_convertable_to_trace_format_mock, add_trace_event_arg1_val_str,
    add_trace_event_arg1_val_trace_string_with_copy, add_trace_event_arg1_val_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_platform_tracing_test;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixinVtable;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use crate::third_party::libc__::src::src::string::to_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl PlatformTracingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const PLATFORM_TRACING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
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
        type_info: std::ptr::null(),
        slots: PlatformTracingTestVtable {
            destroy: PlatformTracingTest::destroy,
            delete: |p0| unsafe {
                PlatformTracingTest::destroy(p0);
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
pub struct PlatformTracingTestTestTraceConfigTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestTraceConfigTest {
    pub unsafe fn test_body(this: *mut Self) {
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::add_included_category(trace_config, c"v8".as_ptr());
        TraceConfig::add_included_category(trace_config, c"disabled-by-default-v8.runtime".as_ptr());
        check_eq_4!(
            TraceConfig::is_systrace_enabled(trace_config),
            false,
            c"trace_config->IsSystraceEnabled() == false"
        );
        check_eq_4!(
            TraceConfig::is_argument_filter_enabled(trace_config),
            false,
            c"trace_config->IsArgumentFilterEnabled() == false"
        );
        check_eq_4!(
            TraceConfig::is_category_group_enabled(trace_config, c"v8".as_ptr()),
            true,
            c"trace_config->IsCategoryGroupEnabled(\"v8\") == true"
        );
        check_eq_4!(
            TraceConfig::is_category_group_enabled(trace_config, c"v8.cpu_profile".as_ptr()),
            false,
            c"trace_config->IsCategoryGroupEnabled(\"v8.cpu_profile\") == false"
        );
        check_eq_4!(
            TraceConfig::is_category_group_enabled(trace_config, c"disabled-by-default-v8.runtime".as_ptr()),
            true,
            c"trace_config->IsCategoryGroupEnabled( \"disabled-by-default-\" \"v8.runtime\") == true"
        );
        check_eq_4!(
            TraceConfig::is_category_group_enabled(trace_config, c"v8,v8.cpu_profile".as_ptr()),
            true,
            c"trace_config->IsCategoryGroupEnabled(\"v8,v8.cpu_profile\") == true"
        );
        check_eq_4!(
            TraceConfig::is_category_group_enabled(trace_config, c"v8,disabled-by-default-v8.runtime".as_ptr()),
            true,
            c"trace_config->IsCategoryGroupEnabled(\"v8,disabled-by-default-v8.runtime\") == true"
        );
        check_eq_4!(
            TraceConfig::is_category_group_enabled(trace_config, c"v8_cpu_profile".as_ptr()),
            false,
            c"trace_config->IsCategoryGroupEnabled(\"v8_cpu_profile\") == false"
        );
        if !trace_config.is_null() {
            TraceConfig::destroy(trace_config);
            rt::operator_delete(trace_config as *mut rt::c_void);
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestTraceConfigTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTraceConfig".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrPlatformTracingTestTestTraceConfigTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestTraceConfigTest>>(TestFactoryImplVtable::<PlatformTracingTestTestTraceConfigTest>::new_platform_tracing_test_test_trace_config_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTestTestTraceConfigTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_TRACE_CONFIG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestTraceConfigTestVtable {
        destroy: PlatformTracingTestTestTraceConfigTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestTraceConfigTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestTraceConfigTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Perfetto doesn't use TraceObject.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceObjectTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestTraceObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(trace_object = TraceObject::construct());
        let category_enabled_flag: u8 = 41;
        TraceObject::initialize(
            trace_object,
            b'X' as i8,
            &raw const category_enabled_flag,
            c"Test.Trace".as_ptr(),
            c"Test.Scope".as_ptr(),
            42,
            123,
            0,
            std::ptr::null_mut::<*const i8>(),
            std::ptr::null::<u8>(),
            std::ptr::null::<usize>(),
            std::ptr::null_mut::<UniquePtrConvertableToTraceFormat>(),
            0,
            1729,
            4104,
        );
        let _cmp = cmp_eq_impl_i8(b'X' as i8, TraceObject::phase(trace_object));
        rt::check!(_cmp, v8_fatal, c"'X' == trace_object.phase()");
        let _cmp = cmp_eq_impl_2(category_enabled_flag, *TraceObject::category_enabled_flag(trace_object));
        rt::check!(_cmp, v8_fatal, c"category_enabled_flag == *trace_object.category_enabled_flag()");
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Test.Trace".as_ptr(), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    TraceObject::name(trace_object),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"Test.Trace\") == std::string(trace_object.name())");
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Test.Scope".as_ptr(), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(t.live(), {
                <basic_string<i8>>::construct_with_s(
                    t_2.p(),
                    TraceObject::scope(trace_object),
                    rt::zeroed!(allocator<i8>),
                );
                t_2.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"Test.Scope\") == std::string(trace_object.scope())");
        let _cmp = cmp_eq_impl_usize(0, TraceObject::duration(trace_object));
        rt::check!(_cmp, v8_fatal, c"0u == trace_object.duration()");
        let _cmp = cmp_eq_impl_usize(0, TraceObject::cpu_duration(trace_object));
        rt::check!(_cmp, v8_fatal, c"0u == trace_object.cpu_duration()");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_trace_object_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestTraceObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTraceObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrPlatformTracingTestTestTraceObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestTraceObjectTest>>(TestFactoryImplVtable::<PlatformTracingTestTestTraceObjectTest>::new_platform_tracing_test_test_trace_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTestTestTraceObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_TRACE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Perfetto doesn't use TraceObject.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestTraceObjectTestVtable {
        destroy: PlatformTracingTestTestTraceObjectTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestTraceObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestTraceObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatMock {
    pub base: ConvertableToTraceFormat,
    pub value: i32,
}

impl ConvertableToTraceFormatMock {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ConvertableToTraceFormat::destroy(this as *mut ConvertableToTraceFormat); }

    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        let mut this = Self { base: ConvertableToTraceFormat::new(), value };
        this.base.vptr = &raw const CONVERTABLE_TO_TRACE_FORMAT_MOCK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn append_as_trace_format(this: *const Self, out: *mut basic_string<i8>) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            add_move_str(
                t_6.p(),
                {
                    add_move_move(
                        t_2.p(),
                        {
                            add_move_str(
                                t_3.p(),
                                {
                                    add_str_move(t_4.p(), c"[".as_ptr(), {
                                        to_string(t.p(), (*this).value);
                                        t.live()
                                    });
                                    t_4.live()
                                },
                                c",".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            to_string(t_5.p(), (*this).value);
                            t_5.live()
                        },
                    );
                    t_2.live()
                },
                c"]".as_ptr(),
            );
            <basic_string<i8>>::add_assign(out, t_6.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatMockVtable {
    pub destroy: unsafe fn(*mut ConvertableToTraceFormatMock),
    pub delete: unsafe fn(*mut ConvertableToTraceFormatMock),
    pub append_as_trace_format: unsafe fn(*const ConvertableToTraceFormatMock, *mut basic_string<i8>),
}

pub static CONVERTABLE_TO_TRACE_FORMAT_MOCK_VTABLE: rt::Const<(rt::VTable<ConvertableToTraceFormatMockVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConvertableToTraceFormatMockVtable {
            destroy: ConvertableToTraceFormatMock::destroy,
            delete: |p0| unsafe {
                ConvertableToTraceFormatMock::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            append_as_trace_format: ConvertableToTraceFormatMock::append_as_trace_format,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceWriter {
    pub base: TraceWriter,
    pub events: VectorStringAllocator,
}

impl MockTraceWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceWriter::new(), events: VectorStringAllocator::new() };
        this.base.vptr = &raw const MOCK_TRACE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MOCK_TRACE_WRITER_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_2(&raw mut (*this).events);
        TraceWriter::destroy(this as *mut TraceWriter);
    }

    #[inline]
    pub unsafe fn append_trace_event(this: *mut Self, trace_event: *mut TraceObject) {
        // TraceObject might not have been initialized.
        let name: *const i8 =
            if !TraceObject::name(trace_event).is_null() { TraceObject::name(trace_event) } else { rt::EMPTY.as_ptr() };
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).events, t.live());
        }
    }

    #[inline]
    pub unsafe fn flush(this: *mut Self) {}

    #[inline]
    pub unsafe fn events(ret: *mut VectorStringAllocator, this: *mut Self) {
        VectorStringAllocator::construct_copy_string(ret, &raw const (*this).events);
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
    type_info: std::ptr::null(),
    slots: MockTraceWriterVtable {
        destroy: MockTraceWriter::destroy,
        delete: |p0| unsafe {
            MockTraceWriter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        append_trace_event: MockTraceWriter::append_trace_event,
        flush: MockTraceWriter::flush,
    },
},));

// Perfetto doesn't use the ring buffer.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTraceBufferRingBufferTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestTraceBufferRingBufferTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We should be able to add CHUNK_SIZE * 2 + 1 trace events.
        let handles_count = (TraceBufferChunk::CHUNK_SIZE * 2 + 1) as i32;
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(2, writer as *mut TraceWriter);
        rt::local!(names, [basic_string<i8>; 129]);
        rt::construct_array(names as *mut basic_string<i8>, rt::len(names), |e_2| <basic_string<i8>>::construct(e_2));
        let _names = rt::guard(names);
        for i in 0..handles_count {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::assign_move((names as *mut basic_string<i8>).offset(i as isize), {
                    add_str_move(t_2.p(), c"Test.EventNo".as_ptr(), {
                        to_string(t.p(), i);
                        t.live()
                    });
                    t_2.live()
                });
            }
        }
        rt::object!(handles = VectorElementOfImplCorpusTypeAllocator::construct(handles_count as usize));
        let category_enabled_flag: u8 = 41;
        let mut i: usize = 0;
        while i < VectorElementOfImplCorpusTypeAllocator::size(handles) {
            let mut trace_object: *mut TraceObject = TraceBufferRingBuffer::add_trace_event(
                ring_buffer as *mut TraceBufferRingBuffer,
                VectorElementOfImplCorpusTypeAllocator::index(handles, i),
            );
            check_not_null!(trace_object, c"(trace_object) != nullptr");
            TraceObject::initialize(
                trace_object,
                b'X' as i8,
                &raw const category_enabled_flag,
                <basic_string<i8>>::c_str((names as *mut basic_string<i8>).add(i)),
                c"Test.Scope".as_ptr(),
                42,
                123,
                0,
                std::ptr::null_mut::<*const i8>(),
                std::ptr::null::<u8>(),
                std::ptr::null::<usize>(),
                std::ptr::null_mut::<UniquePtrConvertableToTraceFormat>(),
                0,
                1729,
                4104,
            );
            trace_object = TraceBufferRingBuffer::get_event_by_handle(
                ring_buffer as *mut TraceBufferRingBuffer,
                *VectorElementOfImplCorpusTypeAllocator::index(handles, i),
            );
            check_not_null!(trace_object, c"(trace_object) != nullptr");
            let _cmp = cmp_eq_impl_i8(b'X' as i8, TraceObject::phase(trace_object));
            rt::check!(_cmp, v8_fatal, c"'X' == trace_object->phase()");
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                cmp_eq_impl_string_2((names as *mut basic_string<i8>).add(i), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        TraceObject::name(trace_object),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                })
            };
            rt::check!(_cmp, v8_fatal, c"names[i] == std::string(trace_object->name())");
            let _cmp = cmp_eq_impl_2(category_enabled_flag, *TraceObject::category_enabled_flag(trace_object));
            rt::check!(_cmp, v8_fatal, c"category_enabled_flag == *trace_object->category_enabled_flag()");
            i += 1;
        }
        // We should only be able to retrieve the last CHUNK_SIZE + 1.
        for i in 0..TraceBufferChunk::CHUNK_SIZE {
            check_null!(
                TraceBufferRingBuffer::get_event_by_handle(
                    ring_buffer as *mut TraceBufferRingBuffer,
                    *VectorElementOfImplCorpusTypeAllocator::index(handles, i)
                ),
                c"(ring_buffer->GetEventByHandle(handles[i])) == nullptr"
            );
        }
        let mut i = TraceBufferChunk::CHUNK_SIZE;
        while i < VectorElementOfImplCorpusTypeAllocator::size(handles) {
            let mut trace_object: *mut TraceObject = TraceBufferRingBuffer::get_event_by_handle(
                ring_buffer as *mut TraceBufferRingBuffer,
                *VectorElementOfImplCorpusTypeAllocator::index(handles, i),
            );
            check_not_null!(trace_object, c"(trace_object) != nullptr");
            // The object properties should be correct.
            let _cmp = cmp_eq_impl_i8(b'X' as i8, TraceObject::phase(trace_object));
            rt::check!(_cmp, v8_fatal, c"'X' == trace_object->phase()");
            let _cmp: bool = {
                rt::temp!(t, basic_string<i8>);
                cmp_eq_impl_string_2((names as *mut basic_string<i8>).add(i), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        TraceObject::name(trace_object),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                })
            };
            rt::check!(_cmp, v8_fatal, c"names[i] == std::string(trace_object->name())");
            let _cmp = cmp_eq_impl_2(category_enabled_flag, *TraceObject::category_enabled_flag(trace_object));
            rt::check!(_cmp, v8_fatal, c"category_enabled_flag == *trace_object->category_enabled_flag()");
            i += 1;
        }
        // Check flush(), that the writer wrote the last CHUNK_SIZE  1 event names.
        TraceBufferRingBuffer::flush(ring_buffer as *mut TraceBufferRingBuffer);
        let mut events = rt::room!(VectorStringAllocator);
        MockTraceWriter::events(&raw mut events, writer);
        let _events = rt::guard(&raw mut events);
        check_eq_3!(
            TraceBufferChunk::CHUNK_SIZE + 1,
            VectorStringAllocator::size(&raw const events),
            c"TraceBufferChunk::kChunkSize + 1 == events.size()"
        );
        for i in TraceBufferChunk::CHUNK_SIZE..VectorElementOfImplCorpusTypeAllocator::size(handles) {
            let _cmp = cmp_eq_impl_string_2(
                (names as *mut basic_string<i8>).add(i),
                VectorStringAllocator::index(&raw mut events, i - TraceBufferChunk::CHUNK_SIZE),
            );
            rt::check!(_cmp, v8_fatal, c"names[i] == events[i - TraceBufferChunk::kChunkSize]");
        }
        if !ring_buffer.is_null() {
            ((**(ring_buffer as *const *const TraceBufferVtable)).delete)(ring_buffer);
        }
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_trace_buffer_ring_buffer_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestTraceBufferRingBufferTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTraceBufferRingBuffer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    97,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                97,
            ),
            UniquePtrPlatformTracingTestTestTraceBufferRingBufferTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestTraceBufferRingBufferTest>>(TestFactoryImplVtable::<PlatformTracingTestTestTraceBufferRingBufferTest>::new_platform_tracing_test_test_trace_buffer_ring_buffer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTestTestTraceBufferRingBufferTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_TRACE_BUFFER_RING_BUFFER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Perfetto doesn't use the ring buffer.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestTraceBufferRingBufferTestVtable {
        destroy: PlatformTracingTestTestTraceBufferRingBufferTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestTraceBufferRingBufferTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestTraceBufferRingBufferTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// Perfetto has an internal JSON exporter.

pub unsafe fn populate_json_writer(writer: *mut TraceWriter) {
    let old_platform = V8::get_current_platform();
    rt::scoped!(
        UniquePtrPlatform,
        default_platform = new_default_platform(
            0,
            IdleTaskSupport::Disabled,
            InProcessStackDumping::Disabled,
            UniquePtrTracingController::new(),
            PriorityMode::DontApply
        )
    );
    V8::set_platform_for_testing(default_platform.get());
    rt::scoped!(UniquePtrTracingController_2, tracing = make_unique_2::<TracingController>());
    let tracing_controller = tracing.get();
    DefaultPlatform::set_tracing_controller(
        default_platform.get() as *mut DefaultPlatform,
        UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
            &raw mut tracing,
        ),
    );
    let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer);
    TracingController::initialize(tracing_controller, ring_buffer);
    let trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
    TraceConfig::add_included_category(trace_config, c"v8-cat".as_ptr());
    TracingController::start_tracing(tracing_controller, trace_config);
    rt::object!(trace_object = TraceObject::construct());
    TraceObject::initialize_for_testing(
        trace_object,
        b'X' as i8,
        TracingController::get_category_group_enabled(tracing_controller, c"v8-cat".as_ptr()),
        c"Test0".as_ptr(),
        std::ptr::null::<i8>(),
        42,
        0x1234,
        0,
        std::ptr::null_mut::<*const i8>(),
        std::ptr::null::<u8>(),
        std::ptr::null::<usize>(),
        std::ptr::null_mut::<UniquePtrConvertableToTraceFormat>(),
        1 << 1,
        11,
        22,
        100,
        50,
        33,
        44,
    );
    ((**(writer as *const *const TraceWriterVtable)).append_trace_event)(writer, trace_object);
    TraceObject::initialize_for_testing(
        trace_object,
        b'Y' as i8,
        TracingController::get_category_group_enabled(tracing_controller, c"v8-cat".as_ptr()),
        c"Test1".as_ptr(),
        std::ptr::null::<i8>(),
        43,
        0x5678,
        0,
        std::ptr::null_mut::<*const i8>(),
        std::ptr::null::<u8>(),
        std::ptr::null::<usize>(),
        std::ptr::null_mut::<UniquePtrConvertableToTraceFormat>(),
        (1 << 7) | (1 << 8),
        55,
        66,
        110,
        55,
        77,
        88,
    );
    ((**(writer as *const *const TraceWriterVtable)).append_trace_event)(writer, trace_object);
    TracingController::stop_tracing(tracing_controller);
    V8::set_platform_for_testing(old_platform);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestJSONTraceWriterTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestJSONTraceWriterTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stream = basic_ostringstream::construct());
        let writer = TraceWriter::create_json_trace_writer(stream as *mut basic_ostream);
        populate_json_writer(writer);
        let mut trace_str = rt::room!(basic_string<i8>);
        basic_ostringstream::str(&raw mut trace_str, stream);
        let _trace_str = rt::guard(&raw mut trace_str);
        rt::object!(basic_string<i8>, expected_trace_str = <basic_string<i8>>::construct_with_s(c"{\"traceEvents\":[{\"pid\":11,\"tid\":22,\"ts\":100,\"tts\":50,\"ph\":\"X\",\"cat\":\"v8-cat\",\"name\":\"Test0\",\"dur\":33,\"tdur\":44,\"id\":\"0x2a\",\"args\":{}},{\"pid\":55,\"tid\":66,\"ts\":110,\"tts\":55,\"ph\":\"Y\",\"cat\":\"v8-cat\",\"name\":\"Test1\",\"dur\":77,\"tdur\":88,\"bind_id\":\"0x5678\",\"flow_in\":true,\"flow_out\":true,\"args\":{}}]}".as_ptr(), rt::zeroed!(allocator<i8>)));
        let _cmp = cmp_eq_impl_string_2(expected_trace_str, &raw const trace_str);
        rt::check!(_cmp, v8_fatal, c"expected_trace_str == trace_str");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_json_trace_writer_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestJSONTraceWriterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestJSONTraceWriter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrPlatformTracingTestTestJSONTraceWriterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestJSONTraceWriterTest>>(TestFactoryImplVtable::<PlatformTracingTestTestJSONTraceWriterTest>::new_platform_tracing_test_test_json_trace_writer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTestTestJSONTraceWriterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestJSONTraceWriterTestVtable {
        destroy: PlatformTracingTestTestJSONTraceWriterTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestJSONTraceWriterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestJSONTraceWriterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestJSONTraceWriterWithCustomtagTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestJSONTraceWriterWithCustomtagTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stream = basic_ostringstream::construct());
        let writer: *mut TraceWriter = {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"customTag".as_ptr(), rt::zeroed!(allocator<i8>));
            TraceWriter::create_json_trace_writer_with_tag(stream as *mut basic_ostream, t.live())
        };
        populate_json_writer(writer);
        let mut trace_str = rt::room!(basic_string<i8>);
        basic_ostringstream::str(&raw mut trace_str, stream);
        let _trace_str = rt::guard(&raw mut trace_str);
        rt::object!(basic_string<i8>, expected_trace_str = <basic_string<i8>>::construct_with_s(c"{\"customTag\":[{\"pid\":11,\"tid\":22,\"ts\":100,\"tts\":50,\"ph\":\"X\",\"cat\":\"v8-cat\",\"name\":\"Test0\",\"dur\":33,\"tdur\":44,\"id\":\"0x2a\",\"args\":{}},{\"pid\":55,\"tid\":66,\"ts\":110,\"tts\":55,\"ph\":\"Y\",\"cat\":\"v8-cat\",\"name\":\"Test1\",\"dur\":77,\"tdur\":88,\"bind_id\":\"0x5678\",\"flow_in\":true,\"flow_out\":true,\"args\":{}}]}".as_ptr(), rt::zeroed!(allocator<i8>)));
        let _cmp = cmp_eq_impl_string_2(expected_trace_str, &raw const trace_str);
        rt::check!(_cmp, v8_fatal, c"expected_trace_str == trace_str");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_json_trace_writer_with_customtag_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestJSONTraceWriterWithCustomtagTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestJSONTraceWriterWithCustomtag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrPlatformTracingTestTestJSONTraceWriterWithCustomtagTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestJSONTraceWriterWithCustomtagTest>>(TestFactoryImplVtable::<PlatformTracingTestTestJSONTraceWriterWithCustomtagTest>::new_platform_tracing_test_test_json_trace_writer_with_customtag_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTestTestJSONTraceWriterWithCustomtagTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_JSON_TRACE_WRITER_WITH_CUSTOMTAG_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestJSONTraceWriterWithCustomtagTestVtable {
        destroy: PlatformTracingTestTestJSONTraceWriterWithCustomtagTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestJSONTraceWriterWithCustomtagTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestJSONTraceWriterWithCustomtagTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn get_json_strings(
    ret_: *mut VectorStringAllocator,
    str_: *const basic_string<i8>,
    param: *const basic_string<i8>,
    start_delim: *const basic_string<i8>,
    end_delim: *const basic_string<i8>,
) {
    let mut pos = <basic_string<i8>>::find(str_, param, 0);
    while pos != usize::MAX {
        let start_pos =
            <basic_string<i8>>::find(str_, start_delim, pos.wrapping_add(<basic_string<i8>>::length(param)));
        let end_pos = <basic_string<i8>>::find(str_, end_delim, start_pos.wrapping_add(1));
        check_ne_2!(start_pos, c"start_pos != std::string::npos");
        check_ne_2!(end_pos, c"end_pos != std::string::npos");
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::substr(
                t.p(),
                str_,
                start_pos.wrapping_add(1),
                end_pos.wrapping_sub(start_pos).wrapping_sub(1),
            );
            VectorStringAllocator::push_back_move_string_basic_string(ret_, t.live());
        }
        pos = <basic_string<i8>>::find(str_, param, pos.wrapping_add(1));
    }
}

// With Perfetto the tracing controller doesn't observe events.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTracingControllerTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestTracingControllerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let old_platform = V8::get_current_platform();
        rt::scoped!(
            UniquePtrPlatform,
            default_platform = new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
                PriorityMode::DontApply
            )
        );
        V8::set_platform_for_testing(default_platform.get());
        rt::scoped!(UniquePtrTracingController_2, tracing = make_unique_2::<TracingController>());
        let tracing_controller = tracing.get();
        DefaultPlatform::set_tracing_controller(
            default_platform.get() as *mut DefaultPlatform,
            UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
                &raw mut tracing,
            ),
        );
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer as *mut TraceWriter);
        TracingController::initialize(tracing_controller, ring_buffer);
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::add_included_category(trace_config, c"v8".as_ptr());
        TracingController::start_tracing(tracing_controller, trace_config);
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC251.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC251.p(),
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
                c"v8.Test".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"v8.Test".as_ptr(),
                h,
            );
        }
        // cat category is not included in default config
        let mut trace_event_unique_category_group_enabled_2 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC253.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_2.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_2 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"cat".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC253.p(),
                trace_event_unique_category_group_enabled_2 as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer_2 = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled_2,
                c"v8.Test2".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer_2,
                trace_event_unique_category_group_enabled_2,
                c"v8.Test2".as_ptr(),
                h,
            );
        }
        let mut trace_event_unique_category_group_enabled_3 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC254.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_3.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_3 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC254.p(),
                trace_event_unique_category_group_enabled_3 as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer_3 = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled_3,
                c"v8.Test3".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer_3,
                trace_event_unique_category_group_enabled_3,
                c"v8.Test3".as_ptr(),
                h,
            );
        }
        TracingController::stop_tracing(tracing_controller);
        let _cmp: bool = {
            rt::temp!(t, VectorStringAllocator);
            MockTraceWriter::events(t.p(), writer);
            cmp_eq_impl_usize(2, VectorStringAllocator::size(t.live()))
        };
        rt::check!(_cmp, v8_fatal, c"2u == writer->events().size()");
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorStringAllocator);
            <basic_string<i8>>::construct_with_s(t.p(), c"v8.Test".as_ptr(), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(
                t.live(),
                VectorStringAllocator::index(
                    {
                        MockTraceWriter::events(t_2.p(), writer);
                        t_2.live()
                    },
                    0,
                ),
            )
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"v8.Test\") == writer->events()[0]");
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorStringAllocator);
            <basic_string<i8>>::construct_with_s(t.p(), c"v8.Test3".as_ptr(), rt::zeroed!(allocator<i8>));
            cmp_eq_impl_string_2(
                t.live(),
                VectorStringAllocator::index(
                    {
                        MockTraceWriter::events(t_2.p(), writer);
                        t_2.live()
                    },
                    1,
                ),
            )
        };
        rt::check!(_cmp, v8_fatal, c"std::string(\"v8.Test3\") == writer->events()[1]");
        V8::set_platform_for_testing(old_platform);
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_tracing_controller_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestTracingControllerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingController".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    232,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                232,
            ),
            UniquePtrPlatformTracingTestTestTracingControllerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestTracingControllerTest>>(TestFactoryImplVtable::<PlatformTracingTestTestTracingControllerTest>::new_platform_tracing_test_test_tracing_controller_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TRACE_EVENT_UNIQUE_ATOMIC251: rt::Global<isize> = rt::Global::new(0);

/// cat category is not included in default config
pub static TRACE_EVENT_UNIQUE_ATOMIC253: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC254: rt::Global<isize> = rt::Global::new(0);

impl PlatformTracingTestTestTracingControllerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_TEST_VTABLE.0.0.slots as *const rt::Table;
        // With Perfetto the tracing controller doesn't observe events.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestTracingControllerTestVtable {
        destroy: PlatformTracingTestTestTracingControllerTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestTracingControllerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestTracingControllerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(stream = basic_ostringstream::construct());
        rt::object!(perfetto_stream = basic_ostringstream::construct());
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
        let kk = &raw mut aa as *mut rt::c_void;
        let mut ll: *const i8 = c"100".as_ptr();
        rt::object!(
            basic_string<i8>,
            mm = <basic_string<i8>>::construct_with_s(c"INIT".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(
            basic_string<i8>,
            mmm = <basic_string<i8>>::construct_with_s(c"\"INIT\"".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        // Create a scope for the tracing controller to terminate the trace writer.
        {
            let old_platform = V8::get_current_platform();
            rt::scoped!(
                UniquePtrPlatform,
                default_platform = new_default_platform(
                    0,
                    IdleTaskSupport::Disabled,
                    InProcessStackDumping::Disabled,
                    UniquePtrTracingController::new(),
                    PriorityMode::DontApply
                )
            );
            V8::set_platform_for_testing(default_platform.get());
            rt::scoped!(UniquePtrTracingController_2, tracing = make_unique_2::<TracingController>());
            let tracing_controller = tracing.get();
            DefaultPlatform::set_tracing_controller(
                default_platform.get() as *mut DefaultPlatform,
                UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
                    &raw mut tracing,
                ),
            );
            let writer = TraceWriter::create_json_trace_writer(stream as *mut basic_ostream);
            let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer);
            TracingController::initialize(tracing_controller, ring_buffer);
            let trace_config =
                rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
            TraceConfig::add_included_category(trace_config, c"v8".as_ptr());
            TracingController::start_tracing(tracing_controller, trace_config);
            {
                let mut trace_event_unique_category_group_enabled =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC308.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC308.p(),
                        trace_event_unique_category_group_enabled as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<usize>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled,
                        c"v8.Test.aa".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"aa".as_ptr(),
                        aa,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer,
                        trace_event_unique_category_group_enabled,
                        c"v8.Test.aa".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_2 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC309.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_2.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_2 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC309.p(),
                        trace_event_unique_category_group_enabled_2 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_2 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<u32>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_2,
                        c"v8.Test.bb".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"bb".as_ptr(),
                        bb,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_2,
                        trace_event_unique_category_group_enabled_2,
                        c"v8.Test.bb".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_3 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC310.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_3.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_3 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC310.p(),
                        trace_event_unique_category_group_enabled_3 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_3 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<u16>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_3,
                        c"v8.Test.cc".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"cc".as_ptr(),
                        cc,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_3,
                        trace_event_unique_category_group_enabled_3,
                        c"v8.Test.cc".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_4 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC311.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_4.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_4 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC311.p(),
                        trace_event_unique_category_group_enabled_4 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_4 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_4 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<u8>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_4,
                        c"v8.Test.dd".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"dd".as_ptr(),
                        dd,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_4,
                        trace_event_unique_category_group_enabled_4,
                        c"v8.Test.dd".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_5 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC312.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_5.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_5 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC312.p(),
                        trace_event_unique_category_group_enabled_5 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_5 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_5 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<isize>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_5,
                        c"v8.Test.ee".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ee".as_ptr(),
                        ee,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_5,
                        trace_event_unique_category_group_enabled_5,
                        c"v8.Test.ee".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_6 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC313.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_6.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_6 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC313.p(),
                        trace_event_unique_category_group_enabled_6 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_6 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_6 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<i32>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_6,
                        c"v8.Test.ff".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ff".as_ptr(),
                        ff,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_6,
                        trace_event_unique_category_group_enabled_6,
                        c"v8.Test.ff".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_7 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC314.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_7.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_7 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC314.p(),
                        trace_event_unique_category_group_enabled_7 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_7 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_7 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<i16>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_7,
                        c"v8.Test.gg".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"gg".as_ptr(),
                        gg,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_7,
                        trace_event_unique_category_group_enabled_7,
                        c"v8.Test.gg".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_8 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC315.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_8.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_8 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC315.p(),
                        trace_event_unique_category_group_enabled_8 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_8 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_8 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<i8>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_8,
                        c"v8.Test.hh".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"hh".as_ptr(),
                        hh,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_8,
                        trace_event_unique_category_group_enabled_8,
                        c"v8.Test.hh".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_9 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC316.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_9.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_9 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC316.p(),
                        trace_event_unique_category_group_enabled_9 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_9 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_9 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<bool>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_9,
                        c"v8.Test.ii".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ii1".as_ptr(),
                        ii1,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_9,
                        trace_event_unique_category_group_enabled_9,
                        c"v8.Test.ii".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_10 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC317.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_10.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_10 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC317.p(),
                        trace_event_unique_category_group_enabled_10 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_10 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_10 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name::<bool>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_10,
                        c"v8.Test.ii".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ii2".as_ptr(),
                        ii2,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_10,
                        trace_event_unique_category_group_enabled_10,
                        c"v8.Test.ii".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_11 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC318.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_11.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_11 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC318.p(),
                        trace_event_unique_category_group_enabled_11 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_11 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_11 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_ref::<f64>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_11,
                        c"v8.Test.jj1".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj1".as_ptr(),
                        jj1,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_11,
                        trace_event_unique_category_group_enabled_11,
                        c"v8.Test.jj1".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_12 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC319.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_12.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_12 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC319.p(),
                        trace_event_unique_category_group_enabled_12 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_12 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_12 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_ref::<f64>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_12,
                        c"v8.Test.jj2".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj2".as_ptr(),
                        jj2,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_12,
                        trace_event_unique_category_group_enabled_12,
                        c"v8.Test.jj2".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_13 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC320.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_13.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_13 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC320.p(),
                        trace_event_unique_category_group_enabled_13 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_13 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_13 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_ref::<f64>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_13,
                        c"v8.Test.jj3".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj3".as_ptr(),
                        jj3,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_13,
                        trace_event_unique_category_group_enabled_13,
                        c"v8.Test.jj3".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_14 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC321.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_14.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_14 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC321.p(),
                        trace_event_unique_category_group_enabled_14 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_14 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_14 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_ref::<f64>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_14,
                        c"v8.Test.jj4".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj4".as_ptr(),
                        jj4,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_14,
                        trace_event_unique_category_group_enabled_14,
                        c"v8.Test.jj4".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_15 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC322.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_15.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_15 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC322.p(),
                        trace_event_unique_category_group_enabled_15 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_15 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_15 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_ref::<f64>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_15,
                        c"v8.Test.jj5".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"jj5".as_ptr(),
                        jj5,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_15,
                        trace_event_unique_category_group_enabled_15,
                        c"v8.Test.jj5".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_16 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC323.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_16.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_16 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC323.p(),
                        trace_event_unique_category_group_enabled_16 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_16 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_16 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2::<rt::c_void>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_16,
                        c"v8.Test.kk".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"kk".as_ptr(),
                        kk,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_16,
                        trace_event_unique_category_group_enabled_16,
                        c"v8.Test.kk".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_17 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC324.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_17.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_17 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC324.p(),
                        trace_event_unique_category_group_enabled_17 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_17 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_17 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_ref::<*const i8>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_17,
                        c"v8.Test.ll".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"ll".as_ptr(),
                        ll,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_17,
                        trace_event_unique_category_group_enabled_17,
                        c"v8.Test.ll".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_18 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC325.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_18.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_18 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC325.p(),
                        trace_event_unique_category_group_enabled_18 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_18 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_18 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_with_arg1_name_2::<TraceStringWithCopy>(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_18,
                        c"v8.Test.mm".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"mm".as_ptr(),
                        &mut TraceStringWithCopy::new(<basic_string<i8>>::c_str(mmm)),
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_18,
                        trace_event_unique_category_group_enabled_18,
                        c"v8.Test.mm".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_19 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC327.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_19.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_19 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC327.p(),
                        trace_event_unique_category_group_enabled_19 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_19 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_19 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_arg1_val_usize(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_19,
                        c"v8.Test2.1".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"aa".as_ptr(),
                        aa,
                        c"ll".as_ptr(),
                        &raw mut ll,
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_19,
                        trace_event_unique_category_group_enabled_19,
                        c"v8.Test2.1".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled_20 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC329.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_20.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_20 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC329.p(),
                        trace_event_unique_category_group_enabled_20 as usize as isize,
                    );
                }
                rt::scoped!(ScopedTracer, trace_event_unique_tracer_20 = ScopedTracer::new());
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_20 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    let h = add_trace_event_arg1_val_trace_string_with_copy(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled_20,
                        c"v8.Test2.2".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0,
                        c"mm1".as_ptr(),
                        &mut TraceStringWithCopy::new(<basic_string<i8>>::c_str(mm)),
                        c"mm2".as_ptr(),
                        &mut TraceStringWithCopy::new(<basic_string<i8>>::c_str(mmm)),
                    );
                    ScopedTracer::initialize(
                        &raw mut trace_event_unique_tracer_20,
                        trace_event_unique_category_group_enabled_20,
                        c"v8.Test2.2".as_ptr(),
                        h,
                    );
                }
                // Check copies are correct.
                let mut trace_event_unique_category_group_enabled_21 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC332.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_21.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_21 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC332.p(),
                        trace_event_unique_category_group_enabled_21 as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_21 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_21,
                        <basic_string<i8>>::c_str(mm),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        (1 << 0) | (2 << 2),
                    );
                }
                let mut trace_event_unique_category_group_enabled_22 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC334.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_22.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_22 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC334.p(),
                        trace_event_unique_category_group_enabled_22 as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_22 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event_arg1_val_str(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_22,
                        <basic_string<i8>>::c_str(mm),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        (1 << 0) | (2 << 2),
                        c"mm1".as_ptr(),
                        <basic_string<i8>>::c_str(mm),
                        c"mm2".as_ptr(),
                        &mut <basic_string<i8>>::c_str(mmm),
                    );
                }
                <basic_string<i8>>::assign_str_2(mm, c"CHANGED".as_ptr());
                <basic_string<i8>>::assign_str_2(mmm, c"CHANGED".as_ptr());
                let mut trace_event_unique_category_group_enabled_23 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC339.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_23.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_23 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC339.p(),
                        trace_event_unique_category_group_enabled_23 as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_23 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    trace_event::add_trace_event(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_23,
                        c"v8.Test".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0 | (2 << 2),
                        c"a1".as_ptr(),
                        rt::new_at(
                            rt::operator_new(size_of::<ConvertableToTraceFormatMock>())
                                as *mut ConvertableToTraceFormatMock,
                            ConvertableToTraceFormatMock::new(42),
                        ),
                    );
                }
                rt::scoped!(
                    UniquePtrConvertableToTraceFormatMock,
                    trace_event_arg = UniquePtrConvertableToTraceFormatMock::with_p(rt::new_at(
                        rt::operator_new(size_of::<ConvertableToTraceFormatMock>())
                            as *mut ConvertableToTraceFormatMock,
                        ConvertableToTraceFormatMock::new(42)
                    ))
                );
                let mut trace_event_unique_category_group_enabled_24 =
                    acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC344.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled_24.is_null() {
                    let object = TraceEventHelper::get_tracing_controller();
                    trace_event_unique_category_group_enabled_24 = ((**(object
                        as *const *const TracingControllerVtable))
                        .get_category_group_enabled)(
                        object, c"v8".as_ptr()
                    );
                    release_store_isize(
                        TRACE_EVENT_UNIQUE_ATOMIC344.p(),
                        trace_event_unique_category_group_enabled_24 as usize as isize,
                    );
                }
                if (relaxed_load_i8(trace_event_unique_category_group_enabled_24 as *const i8) as i32
                    & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                        | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                    != 0
                {
                    add_trace_event_arg1_val_convertable_to_trace_format_mock(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled_24,
                        c"v8.Test".as_ptr(),
                        std::ptr::null::<i8>(),
                        NO_ID,
                        NO_ID,
                        0 | (2 << 2),
                        c"a1".as_ptr(),
                        &raw mut trace_event_arg,
                        c"a2".as_ptr(),
                        &mut rt::new_at(
                            rt::operator_new(size_of::<ConvertableToTraceFormatMock>())
                                as *mut ConvertableToTraceFormatMock,
                            ConvertableToTraceFormatMock::new(123),
                        ),
                    );
                }
            }
            TracingController::stop_tracing(tracing_controller);
            V8::set_platform_for_testing(old_platform);
        }
        let mut trace_str = rt::room!(basic_string<i8>);
        basic_ostringstream::str(&raw mut trace_str, stream);
        let _trace_str = rt::guard(&raw mut trace_str);
        rt::scoped!(VectorStringAllocator, all_args = VectorStringAllocator::new());
        rt::scoped!(VectorStringAllocator, all_names = VectorStringAllocator::new());
        rt::scoped!(VectorStringAllocator, all_cats = VectorStringAllocator::new());
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"\"args\"".as_ptr(), rt::zeroed!(allocator<i8>));
            get_json_strings(
                &raw mut all_args,
                &raw const trace_str,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"\"name\"".as_ptr(), rt::zeroed!(allocator<i8>));
            get_json_strings(
                &raw mut all_names,
                &raw const trace_str,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"\"cat\"".as_ptr(), rt::zeroed!(allocator<i8>));
            get_json_strings(
                &raw mut all_cats,
                &raw const trace_str,
                t.live(),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
            );
        }
        let _cmp = cmp_eq_impl_u32(VectorStringAllocator::size(&raw const all_args), 24);
        rt::check!(_cmp, v8_fatal, c"all_args.size() == 24u");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 0), c"\"aa\":11".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[0] == \"\\\"aa\\\":11\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 1), c"\"bb\":22".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[1] == \"\\\"bb\\\":22\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 2), c"\"cc\":33".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[2] == \"\\\"cc\\\":33\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 3), c"\"dd\":44".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[3] == \"\\\"dd\\\":44\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 4), c"\"ee\":-55".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[4] == \"\\\"ee\\\":-55\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 5), c"\"ff\":-66".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[5] == \"\\\"ff\\\":-66\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 6), c"\"gg\":-77".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[6] == \"\\\"gg\\\":-77\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 7), c"\"hh\":-88".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[7] == \"\\\"hh\\\":-88\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 8), c"\"ii1\":true".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_args[8] == \"\\\"ii1\\\":true\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 9),
            c"\"ii2\":false".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[9] == \"\\\"ii2\\\":false\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 10),
            c"\"jj1\":99.0".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[10] == \"\\\"jj1\\\":99.0\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 11),
            c"\"jj2\":1e+100".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[11] == \"\\\"jj2\\\":1e+100\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 12),
            c"\"jj3\":\"NaN\"".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[12] == \"\\\"jj3\\\":\\\"NaN\\\"\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 13),
            c"\"jj4\":\"Infinity\"".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[13] == \"\\\"jj4\\\":\\\"Infinity\\\"\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 14),
            c"\"jj5\":\"-Infinity\"".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[14] == \"\\\"jj5\\\":\\\"-Infinity\\\"\"");
        rt::object!(pointer_stream = basic_ostringstream::construct());
        print_str(
            basic_ostream::shl_void(
                print_str(pointer_stream as *mut basic_ostream, c"\"kk\":\"".as_ptr()),
                &raw mut aa as *const rt::c_void,
            ),
            c"\"".as_ptr(),
        );
        let _cmp: bool = {
            rt::temp!(t, basic_string<i8>);
            cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_args, 15), {
                basic_ostringstream::str(t.p(), pointer_stream);
                t.live()
            })
        };
        rt::check!(_cmp, v8_fatal, c"all_args[15] == pointer_stream.str()");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 16),
            c"\"ll\":\"100\"".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[16] == \"\\\"ll\\\":\\\"100\\\"\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 17),
            c"\"mm\":\"\\\"INIT\\\"\"".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[17] == \"\\\"mm\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_names, 18), c"v8.Test2.1".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_names[18] == \"v8.Test2.1\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 18),
            c"\"aa\":11,\"ll\":\"100\"".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[18] == \"\\\"aa\\\":11,\\\"ll\\\":\\\"100\\\"\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 19),
            c"\"mm1\":\"INIT\",\"mm2\":\"\\\"INIT\\\"\"".as_ptr(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"all_args[19] == \"\\\"mm1\\\":\\\"INIT\\\",\\\"mm2\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_names, 20), c"INIT".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_names[20] == \"INIT\"");
        let _cmp =
            logging::cmp_eq_impl_string_2(VectorStringAllocator::index(&raw mut all_names, 21), c"INIT".as_ptr());
        rt::check!(_cmp, v8_fatal, c"all_names[21] == \"INIT\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 21),
            c"\"mm1\":\"INIT\",\"mm2\":\"\\\"INIT\\\"\"".as_ptr(),
        );
        rt::check!(
            _cmp,
            v8_fatal,
            c"all_args[21] == \"\\\"mm1\\\":\\\"INIT\\\",\\\"mm2\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 22),
            c"\"a1\":[42,42]".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[22] == \"\\\"a1\\\":[42,42]\"");
        let _cmp = logging::cmp_eq_impl_string_2(
            VectorStringAllocator::index(&raw mut all_args, 23),
            c"\"a1\":[42,42],\"a2\":[123,123]".as_ptr(),
        );
        rt::check!(_cmp, v8_fatal, c"all_args[23] == \"\\\"a1\\\":[42,42],\\\"a2\\\":[123,123]\"");
    }
}

pub static PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_test_tracing_controller_multiple_args_and_copy_test_test_info() {
    *PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TestTracingControllerMultipleArgsAndCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    264,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                264,
            ),
            UniquePtrPlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest>>(TestFactoryImplVtable::<PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest>::new_platform_tracing_test_test_tracing_controller_multiple_args_and_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TEST_TRACING_CONTROLLER_MULTIPLE_ARGS_AND_COPY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTestVtable {
        destroy: PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTestTracingControllerMultipleArgsAndCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl TraceStateObserverImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceStateObserver::new(), enabled_count: 0, disabled_count: 0 };
        this.base.vptr = &raw const TRACE_STATE_OBSERVER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceStateObserver::destroy(this as *mut TraceStateObserver); }

    #[inline]
    pub unsafe fn on_trace_enabled(this: *mut Self) { (*this).enabled_count = (*this).enabled_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn on_trace_disabled(this: *mut Self) {
        (*this).disabled_count = (*this).disabled_count.wrapping_add(1);
    }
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
        type_info: std::ptr::null(),
        slots: TraceStateObserverImplVtable {
            destroy: TraceStateObserverImpl::destroy,
            delete: |p0| unsafe {
                TraceStateObserverImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_trace_enabled: TraceStateObserverImpl::on_trace_enabled,
            on_trace_disabled: TraceStateObserverImpl::on_trace_disabled,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestTracingObserversTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestTracingObserversTest {
    pub unsafe fn test_body(this: *mut Self) {
        let old_platform = V8::get_current_platform();
        rt::scoped!(
            UniquePtrPlatform,
            default_platform = new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
                PriorityMode::DontApply
            )
        );
        V8::set_platform_for_testing(default_platform.get());
        rt::scoped!(UniquePtrTracingController_2, tracing = make_unique_2::<TracingController>());
        let tracing_controller = tracing.get();
        DefaultPlatform::set_tracing_controller(
            default_platform.get() as *mut DefaultPlatform,
            UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
                &raw mut tracing,
            ),
        );
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer as *mut TraceWriter);
        TracingController::initialize(tracing_controller, ring_buffer);
        let mut trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::add_included_category(trace_config, c"v8".as_ptr());
        let mut observer = TraceStateObserverImpl::new();
        TracingController::add_trace_state_observer(tracing_controller, &raw mut observer as *mut TraceStateObserver);
        check_eq!(0, observer.enabled_count, c"0 == observer.enabled_count");
        check_eq!(0, observer.disabled_count, c"0 == observer.disabled_count");
        TracingController::start_tracing(tracing_controller, trace_config);
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(0, observer.disabled_count, c"0 == observer.disabled_count");
        let mut observer2 = TraceStateObserverImpl::new();
        TracingController::add_trace_state_observer(tracing_controller, &raw mut observer2 as *mut TraceStateObserver);
        check_eq!(1, observer2.enabled_count, c"1 == observer2.enabled_count");
        check_eq!(0, observer2.disabled_count, c"0 == observer2.disabled_count");
        TracingController::remove_trace_state_observer(
            tracing_controller,
            &raw mut observer2 as *mut TraceStateObserver,
        );
        check_eq!(1, observer2.enabled_count, c"1 == observer2.enabled_count");
        check_eq!(0, observer2.disabled_count, c"0 == observer2.disabled_count");
        TracingController::stop_tracing(tracing_controller);
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(1, observer.disabled_count, c"1 == observer.disabled_count");
        check_eq!(1, observer2.enabled_count, c"1 == observer2.enabled_count");
        check_eq!(0, observer2.disabled_count, c"0 == observer2.disabled_count");
        TracingController::remove_trace_state_observer(
            tracing_controller,
            &raw mut observer as *mut TraceStateObserver,
        );
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(1, observer.disabled_count, c"1 == observer.disabled_count");
        trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TracingController::start_tracing(tracing_controller, trace_config);
        TracingController::stop_tracing(tracing_controller);
        check_eq!(1, observer.enabled_count, c"1 == observer.enabled_count");
        check_eq!(1, observer.disabled_count, c"1 == observer.disabled_count");
        V8::set_platform_for_testing(old_platform);
    }
}

pub static PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_tracing_observers_test_test_info() {
    *PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestTracingObserversTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TracingObservers".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    410,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                410,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                410,
            ),
            UniquePtrPlatformTracingTestTracingObserversTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestTracingObserversTest>>(TestFactoryImplVtable::<PlatformTracingTestTracingObserversTest>::new_platform_tracing_test_tracing_observers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTestTracingObserversTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_TRACING_OBSERVERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestTracingObserversTestVtable {
        destroy: PlatformTracingTestTracingObserversTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestTracingObserversTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestTracingObserversTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

// With Perfetto the tracing controller doesn't observe events.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWritingThread {
    pub base: Thread,
    pub stopped: atomic<bool, AtomicBaseBool>,
    pub tracing_controller: *mut TracingController,
}

impl TraceWritingThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, tracing_controller: *mut TracingController) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"TraceWritingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TRACE_WRITING_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).stopped = atomic::<bool, AtomicBaseBool>::from_d(false);
        (*this).tracing_controller = tracing_controller;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while !AtomicBaseBool::load(&raw const (*this).stopped.base, MEMORY_ORDER_SEQ_CST) {
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC485.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object, c"v8".as_ptr()
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC485.p(),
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
                    c"v8.Test".as_ptr(),
                    std::ptr::null::<i8>(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                ScopedTracer::initialize(
                    &raw mut trace_event_unique_tracer,
                    trace_event_unique_category_group_enabled,
                    c"v8.Test".as_ptr(),
                    h,
                );
            }
            TracingController::add_trace_event(
                (*this).tracing_controller,
                b'A' as i8,
                std::ptr::null::<u8>(),
                c"v8".as_ptr(),
                rt::EMPTY.as_ptr(),
                1,
                1,
                0,
                std::ptr::null_mut::<*const i8>(),
                std::ptr::null::<u8>(),
                std::ptr::null::<usize>(),
                std::ptr::null_mut::<UniquePtrConvertableToTraceFormat>(),
                0,
            );
            TracingController::add_trace_event_with_timestamp(
                (*this).tracing_controller,
                b'A' as i8,
                std::ptr::null::<u8>(),
                c"v8".as_ptr(),
                rt::EMPTY.as_ptr(),
                1,
                1,
                0,
                std::ptr::null_mut::<*const i8>(),
                std::ptr::null::<u8>(),
                std::ptr::null::<usize>(),
                std::ptr::null_mut::<UniquePtrConvertableToTraceFormat>(),
                0,
                0,
            );
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC485: rt::Global<isize> = rt::Global::new(0);

impl TraceWritingThread {
    #[inline]
    pub unsafe fn stop(this: *mut Self) {
        AtomicBaseBool::store(&raw mut (*this).stopped.base, true, MEMORY_ORDER_SEQ_CST);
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
    unsafe fn destroy(this: *mut TraceWritingThread) { TraceWritingThread::destroy(this) }
}

pub static TRACE_WRITING_THREAD_VTABLE: rt::Const<(rt::VTable<TraceWritingThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceWritingThreadVtable {
            destroy: TraceWritingThread::destroy,
            delete: |p0| unsafe {
                TraceWritingThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: TraceWritingThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTestAddTraceEventMultiThreadedTest {
    pub base: PlatformTracingTest,
}

impl PlatformTracingTestAddTraceEventMultiThreadedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let old_platform = V8::get_current_platform();
        rt::scoped!(
            UniquePtrPlatform,
            default_platform = new_default_platform(
                0,
                IdleTaskSupport::Disabled,
                InProcessStackDumping::Disabled,
                UniquePtrTracingController::new(),
                PriorityMode::DontApply
            )
        );
        V8::set_platform_for_testing(default_platform.get());
        rt::scoped!(UniquePtrTracingController_2, tracing = make_unique_2::<TracingController>());
        let tracing_controller = tracing.get();
        DefaultPlatform::set_tracing_controller(
            default_platform.get() as *mut DefaultPlatform,
            UniquePtrTracingController::from_unique_ptr::<UniquePtrTracingController_2, TracingController>(
                &raw mut tracing,
            ),
        );
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::create_trace_buffer_ring_buffer(1, writer as *mut TraceWriter);
        TracingController::initialize(tracing_controller, ring_buffer);
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::add_included_category(trace_config, c"v8".as_ptr());
        TracingController::start_tracing(tracing_controller, trace_config);
        rt::object!(thread = TraceWritingThread::construct(tracing_controller));
        Thread::start_synchronously(thread as *mut Thread);
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC522.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC522.p(),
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
                c"v8.Test2".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"v8.Test2".as_ptr(),
                h,
            );
        }
        let mut trace_event_unique_category_group_enabled_2 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC523.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_2.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_2 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC523.p(),
                trace_event_unique_category_group_enabled_2 as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer_2 = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled_2,
                c"v8.Test2".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer_2,
                trace_event_unique_category_group_enabled_2,
                c"v8.Test2".as_ptr(),
                h,
            );
        }
        OS::sleep(TimeDelta::from_milliseconds(10));
        TracingController::stop_tracing(tracing_controller);
        TraceWritingThread::stop(thread);
        Thread::join(thread as *mut Thread);
        V8::set_platform_for_testing(old_platform);
    }
}

pub static PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_platform_tracing_test_add_trace_event_multi_threaded_test_test_info() {
    *PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPlatformTracingTestAddTraceEventMultiThreadedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddTraceEventMultiThreaded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    501,
                );
                t_2.live()
            },
            get_type_id_platform_tracing_test(),
            SuiteApiResolver::<PlatformTracingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver::<PlatformTracingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                501,
            ),
            UniquePtrPlatformTracingTestAddTraceEventMultiThreadedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PlatformTracingTestAddTraceEventMultiThreadedTest>>(TestFactoryImplVtable::<PlatformTracingTestAddTraceEventMultiThreadedTest>::new_platform_tracing_test_add_trace_event_multi_threaded_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TRACE_EVENT_UNIQUE_ATOMIC522: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC523: rt::Global<isize> = rt::Global::new(0);

impl PlatformTracingTestAddTraceEventMultiThreadedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PlatformTracingTest::construct(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PLATFORM_TRACING_TEST_ADD_TRACE_EVENT_MULTI_THREADED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { PlatformTracingTest::destroy(this as *mut PlatformTracingTest); }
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
    type_info: std::ptr::null(),
    slots: PlatformTracingTestAddTraceEventMultiThreadedTestVtable {
        destroy: PlatformTracingTestAddTraceEventMultiThreadedTest::destroy,
        delete: |p0| unsafe {
            PlatformTracingTestAddTraceEventMultiThreadedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PlatformTracingTestAddTraceEventMultiThreadedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
