// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/libplatform/tracing-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::libplatform::libplatform::{idle_task_support, in_process_stack_dumping, priority_mode};
use crate::include::libplatform::v8_tracing::{
    TraceBuffer, TraceBufferChunk, TraceBuffer_vtable, TraceConfig, TraceObject, TraceWriter, TraceWriter_vtable,
    TracingController,
};
use crate::include::v8_platform::{
    ConvertableToTraceFormat, TracingController_TraceStateObserver, TracingController_vtable,
};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr_atomic_d82f7};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2b85_42b85, __Cr_unique_ptr_514d_091c223b460d514d, __Cr_unique_ptr_TracingController_f7ec3,
    make_unique_T_712, unique_ptr_0a02, unique_ptr_67ab, unique_ptr_6deb, unique_ptr_98f2,
    unique_ptr_ConvertableToTraceFormat, unique_ptr_ConvertableToTraceFormatMock, unique_ptr_aba9, unique_ptr_f5b0,
    unique_ptr_ffd4,
};
use crate::lib::__vector::vector::{vector_ElementOfImplCorpusType, vector_string};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8_3740,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734,
};
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize, CmpEQImpl_usize_usize, CmpNEImpl_usize_usize, V8_Fatal,
    base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::platform::platform::{OS, Thread, Thread_Options};
use crate::src::base::platform::time::TimeDelta;
use crate::src::copies::base::logging::{CmpEQImpl_i8_i8, CmpEQImpl_usize_u32};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_TracingController_0;
use crate::src::init::v8::V8;
use crate::src::libplatform::default_platform::{DefaultPlatform, NewDefaultPlatform};
use crate::src::libplatform::tracing::trace_buffer::TraceBufferRingBuffer;
use crate::src::tracing::trace_event::{
    AddTraceEvent, AddTraceEvent_i8_ptr, ScopedTracer, TraceEventHelper, TraceStringWithCopy,
    kEnabledForEventCallback_CategoryGroupEnabledFlags, kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_string_ref_const_i8_ptr;
use crate::test_::unittests::copies::src::tracing::trace_event::{
    AddTraceEvent_4b5f, AddTraceEvent_8de4, AddTraceEvent_ConvertableToTraceFormatMock_ptr,
    AddTraceEvent_TraceStringWithCopy, AddTraceEvent_bool_ref, AddTraceEvent_const_i8_ptr_const_i8_ptr,
    AddTraceEvent_f64_ref, AddTraceEvent_i16_ref, AddTraceEvent_i8_ptr_ref, AddTraceEvent_i8_ref,
    AddTraceEvent_isize_ref, AddTraceEvent_u16_ref, AddTraceEvent_u32_ref, AddTraceEvent_u8_ref,
    AddTraceEvent_usize_ref, AddTraceEvent_usize_ref_i8_ptr_ref, AddTraceEvent_void_ptr_ref,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_PlatformTracingTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use crate::third_party::libc__::src::src::string::to_string_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest),
    pub delete: unsafe fn(*mut PlatformTracingTest),
    pub SetUp: unsafe fn(*mut PlatformTracingTest),
    pub TearDown: unsafe fn(*mut PlatformTracingTest),
    pub TestBody: unsafe fn(*mut PlatformTracingTest),
    pub Setup: unsafe fn(*mut PlatformTracingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_VTABLE: rt::Const<(rt::VTable<PlatformTracingTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PlatformTracingTest_vtable {
            destroy: PlatformTracingTest::dtor,
            delete: |p0| unsafe {
                PlatformTracingTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PlatformTracingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const PlatformTracingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTraceConfig_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTraceConfig_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestTraceConfig_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestTraceConfig_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestTraceConfig_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestTraceConfig_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestTraceConfig_Test),
    pub Setup: unsafe fn(*mut PlatformTracingTest_TestTraceConfig_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestTraceConfig_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestTraceConfig_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestTraceConfig_Test_vtable {
        destroy: PlatformTracingTest_TestTraceConfig_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestTraceConfig_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestTraceConfig_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestTraceConfig_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestTraceConfig_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::AddIncludedCategory(trace_config, c"v8".as_ptr());
        TraceConfig::AddIncludedCategory(trace_config, c"disabled-by-default-v8.runtime".as_ptr());
        let _cmp = CmpEQImpl_bool_bool(TraceConfig::IsSystraceEnabled(trace_config), false);
        rt::check!(_cmp, V8_Fatal, c"trace_config->IsSystraceEnabled() == false");
        let _cmp = CmpEQImpl_bool_bool(TraceConfig::IsArgumentFilterEnabled(trace_config), false);
        rt::check!(_cmp, V8_Fatal, c"trace_config->IsArgumentFilterEnabled() == false");
        let _cmp = CmpEQImpl_bool_bool(TraceConfig::IsCategoryGroupEnabled(trace_config, c"v8".as_ptr()), true);
        rt::check!(_cmp, V8_Fatal, c"trace_config->IsCategoryGroupEnabled(\"v8\") == true");
        let _cmp =
            CmpEQImpl_bool_bool(TraceConfig::IsCategoryGroupEnabled(trace_config, c"v8.cpu_profile".as_ptr()), false);
        rt::check!(_cmp, V8_Fatal, c"trace_config->IsCategoryGroupEnabled(\"v8.cpu_profile\") == false");
        let _cmp = CmpEQImpl_bool_bool(
            TraceConfig::IsCategoryGroupEnabled(trace_config, c"disabled-by-default-v8.runtime".as_ptr()),
            true,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"trace_config->IsCategoryGroupEnabled( \"disabled-by-default-\" \"v8.runtime\") == true"
        );
        let _cmp =
            CmpEQImpl_bool_bool(TraceConfig::IsCategoryGroupEnabled(trace_config, c"v8,v8.cpu_profile".as_ptr()), true);
        rt::check!(_cmp, V8_Fatal, c"trace_config->IsCategoryGroupEnabled(\"v8,v8.cpu_profile\") == true");
        let _cmp = CmpEQImpl_bool_bool(
            TraceConfig::IsCategoryGroupEnabled(trace_config, c"v8,disabled-by-default-v8.runtime".as_ptr()),
            true,
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"trace_config->IsCategoryGroupEnabled(\"v8,disabled-by-default-v8.runtime\") == true"
        );
        let _cmp =
            CmpEQImpl_bool_bool(TraceConfig::IsCategoryGroupEnabled(trace_config, c"v8_cpu_profile".as_ptr()), false);
        rt::check!(_cmp, V8_Fatal, c"trace_config->IsCategoryGroupEnabled(\"v8_cpu_profile\") == false");
        if !trace_config.is_null() {
            TraceConfig::dtor(trace_config);
            rt::operator_delete(trace_config as *mut rt::c_void);
        }
    }
}

pub static PlatformTracingTest_TestTraceConfig_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestTraceConfig_Test_test_info_() {
    *PlatformTracingTest_TestTraceConfig_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ffd4);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestTraceConfig".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_PlatformTracingTest(),
                SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                    27,
                ),
                SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                    27,
                ),
                unique_ptr_ffd4::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_TestTraceConfig_Test>>(
                        TestFactoryImpl::<PlatformTracingTest_TestTraceConfig_Test>::internal_new_83260(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PlatformTracingTest_TestTraceConfig_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

// Perfetto doesn't use TraceObject.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTraceObject_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTraceObject_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestTraceObject_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestTraceObject_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestTraceObject_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestTraceObject_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestTraceObject_Test),
    pub Setup: unsafe fn(*mut PlatformTracingTest_TestTraceObject_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestTraceObject_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestTraceObject_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestTraceObject_Test_vtable {
        destroy: PlatformTracingTest_TestTraceObject_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestTraceObject_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestTraceObject_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestTraceObject_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestTraceObject_Test_VTABLE.0.0.slots as *const rt::Table;
        // Perfetto doesn't use TraceObject.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(trace_object, TraceObject);
        TraceObject::ctor(trace_object);
        let _trace_object = rt::guard(trace_object);
        let category_enabled_flag: u8 = 41;
        TraceObject::Initialize(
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
            std::ptr::null_mut::<unique_ptr_ConvertableToTraceFormat>(),
            0,
            1729,
            4104,
        );
        let _cmp = CmpEQImpl_i8_i8(b'X' as i8, TraceObject::phase(trace_object));
        rt::check!(_cmp, V8_Fatal, c"'X' == trace_object.phase()");
        let _cmp =
            base_CmpEQImpl_T_T_424_16181(category_enabled_flag, *TraceObject::category_enabled_flag(trace_object));
        rt::check!(_cmp, V8_Fatal, c"category_enabled_flag == *trace_object.category_enabled_flag()");
        let _cmp: bool = {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"Test.Trace".as_ptr(), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(t_1.live(), {
                <basic_string<i8>>::ctor_0(t_2.p(), TraceObject::name(trace_object), rt::zeroed!(allocator<i8>));
                t_2.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(\"Test.Trace\") == std::string(trace_object.name())");
        let _cmp: bool = {
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"Test.Scope".as_ptr(), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(t_3.live(), {
                <basic_string<i8>>::ctor_0(t_4.p(), TraceObject::scope(trace_object), rt::zeroed!(allocator<i8>));
                t_4.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(\"Test.Scope\") == std::string(trace_object.scope())");
        let _cmp = CmpEQImpl_usize(0, TraceObject::duration(trace_object));
        rt::check!(_cmp, V8_Fatal, c"0u == trace_object.duration()");
        let _cmp = CmpEQImpl_usize(0, TraceObject::cpu_duration(trace_object));
        rt::check!(_cmp, V8_Fatal, c"0u == trace_object.cpu_duration()");
    }
}

pub static PlatformTracingTest_TestTraceObject_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestTraceObject_Test_test_info_() {
    *PlatformTracingTest_TestTraceObject_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_aba9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TestTraceObject".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_PlatformTracingTest(),
                SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                    50,
                ),
                SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                    50,
                ),
                unique_ptr_aba9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_TestTraceObject_Test>>(
                        TestFactoryImpl::<PlatformTracingTest_TestTraceObject_Test>::internal_new_a0648(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PlatformTracingTest_TestTraceObject_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatMock {
    pub base: ConvertableToTraceFormat,
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConvertableToTraceFormatMock_vtable {
    pub destroy: unsafe fn(*mut ConvertableToTraceFormatMock),
    pub delete: unsafe fn(*mut ConvertableToTraceFormatMock),
    pub AppendAsTraceFormat: unsafe fn(*const ConvertableToTraceFormatMock, *mut basic_string<i8>),
}

pub static ConvertableToTraceFormatMock_VTABLE: rt::Const<(rt::VTable<ConvertableToTraceFormatMock_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConvertableToTraceFormatMock_vtable {
            destroy: ConvertableToTraceFormatMock::dtor,
            delete: |p0| unsafe {
                ConvertableToTraceFormatMock::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AppendAsTraceFormat: ConvertableToTraceFormatMock::AppendAsTraceFormat,
        },
    },));

impl ConvertableToTraceFormatMock {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ConvertableToTraceFormat::dtor(this as *mut ConvertableToTraceFormat); }

    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        let mut this = Self { base: ConvertableToTraceFormat::new(), value_: value };
        this.base.vptr = &raw const ConvertableToTraceFormatMock_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn AppendAsTraceFormat(this: *const Self, out: *mut basic_string<i8>) {
        {
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_1, basic_string<i8>);
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                t_1.p(),
                {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                        t_2.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                                t_3.p(),
                                {
                                    op_add_i8_char_traits_i8_allocator_i8_3740(t_4.p(), c"[".as_ptr(), {
                                        to_string_i32(t_5.p(), (*this).value_);
                                        t_5.live()
                                    });
                                    t_4.live()
                                },
                                c",".as_ptr(),
                            );
                            t_3.live()
                        },
                        {
                            to_string_i32(t_6.p(), (*this).value_);
                            t_6.live()
                        },
                    );
                    t_2.live()
                },
                c"]".as_ptr(),
            );
            <basic_string<i8>>::op_add_assign_string_ref(out, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceWriter {
    pub base: TraceWriter,
    pub events_: vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTraceWriter_vtable {
    pub destroy: unsafe fn(*mut MockTraceWriter),
    pub delete: unsafe fn(*mut MockTraceWriter),
    pub AppendTraceEvent: unsafe fn(*mut MockTraceWriter, *mut TraceObject),
    pub Flush: unsafe fn(*mut MockTraceWriter),
}

pub static MockTraceWriter_VTABLE: rt::Const<(rt::VTable<MockTraceWriter_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTraceWriter_vtable {
        destroy: MockTraceWriter::dtor,
        delete: |p0| unsafe {
            MockTraceWriter::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        AppendTraceEvent: MockTraceWriter::AppendTraceEvent,
        Flush: MockTraceWriter::Flush,
    },
},));

impl MockTraceWriter {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceWriter::new(), events_: vector_string::new() };
        this.base.vptr = &raw const MockTraceWriter_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTraceWriter_VTABLE.0.0.slots as *const rt::Table;
        vector_string::__Cr_dtor_617c0(&raw mut (*this).events_);
        TraceWriter::dtor(this as *mut TraceWriter);
    }

    #[inline]
    pub unsafe fn AppendTraceEvent(this: *mut Self, trace_event: *mut TraceObject) {
        // TraceObject might not have been initialized.
        let name: *const i8 =
            if !TraceObject::name(trace_event).is_null() { TraceObject::name(trace_event) } else { rt::EMPTY.as_ptr() };
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), name, rt::zeroed!(allocator<i8>));
            vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*this).events_, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn Flush(this: *mut Self) {}

    #[inline]
    pub unsafe fn events(ret: *mut vector_string, this: *mut Self) {
        vector_string::__Cr_ctor_vector_string_ref_80f08(ret, &raw const (*this).events_);
    }
}

// Perfetto doesn't use the ring buffer.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTraceBufferRingBuffer_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTraceBufferRingBuffer_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestTraceBufferRingBuffer_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestTraceBufferRingBuffer_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestTraceBufferRingBuffer_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestTraceBufferRingBuffer_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestTraceBufferRingBuffer_Test),
    pub Setup:
        unsafe fn(*mut PlatformTracingTest_TestTraceBufferRingBuffer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestTraceBufferRingBuffer_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestTraceBufferRingBuffer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestTraceBufferRingBuffer_Test_vtable {
        destroy: PlatformTracingTest_TestTraceBufferRingBuffer_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestTraceBufferRingBuffer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestTraceBufferRingBuffer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestTraceBufferRingBuffer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestTraceBufferRingBuffer_Test_VTABLE.0.0.slots as *const rt::Table;
        // Perfetto doesn't use the ring buffer.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We should be able to add kChunkSize * 2 + 1 trace events.
        let HANDLES_COUNT = (TraceBufferChunk::kChunkSize * 2 + 1) as i32;
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(2, writer as *mut TraceWriter);
        rt::local!(names, [basic_string<i8>; 129]);
        rt::construct_array(names as *mut basic_string<i8>, rt::len(names), |e_2| <basic_string<i8>>::ctor(e_2));
        let _names = rt::guard(names);
        for i in 0..HANDLES_COUNT {
            {
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
                    (names as *mut basic_string<i8>).offset(i as isize),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_3740(t_3.p(), c"Test.EventNo".as_ptr(), {
                            to_string_i32(t_4.p(), i);
                            t_4.live()
                        });
                        t_3.live()
                    },
                );
            }
        }
        rt::local!(handles, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(handles, HANDLES_COUNT as usize);
        let _handles = rt::guard(handles);
        let category_enabled_flag: u8 = 41;
        let mut i: usize = 0;
        while i < vector_ElementOfImplCorpusType::size(handles) {
            let mut trace_object: *mut TraceObject = TraceBufferRingBuffer::AddTraceEvent(
                ring_buffer as *mut TraceBufferRingBuffer,
                vector_ElementOfImplCorpusType::op_index(handles, i),
            );
            rt::check!(!trace_object.is_null(), V8_Fatal, c"(trace_object) != nullptr");
            TraceObject::Initialize(
                trace_object,
                b'X' as i8,
                &raw const category_enabled_flag,
                <basic_string<i8>>::__Cr_c_str_const_e0295((names as *mut basic_string<i8>).add(i)),
                c"Test.Scope".as_ptr(),
                42,
                123,
                0,
                std::ptr::null_mut::<*const i8>(),
                std::ptr::null::<u8>(),
                std::ptr::null::<usize>(),
                std::ptr::null_mut::<unique_ptr_ConvertableToTraceFormat>(),
                0,
                1729,
                4104,
            );
            trace_object = TraceBufferRingBuffer::GetEventByHandle(
                ring_buffer as *mut TraceBufferRingBuffer,
                *vector_ElementOfImplCorpusType::op_index(handles, i),
            );
            rt::check!(!trace_object.is_null(), V8_Fatal, c"(trace_object) != nullptr");
            let _cmp = CmpEQImpl_i8_i8(b'X' as i8, TraceObject::phase(trace_object));
            rt::check!(_cmp, V8_Fatal, c"'X' == trace_object->phase()");
            let _cmp: bool = {
                rt::temp!(t_5, basic_string<i8>);
                CmpEQImpl_string_ref_string_ref((names as *mut basic_string<i8>).add(i), {
                    <basic_string<i8>>::ctor_0(t_5.p(), TraceObject::name(trace_object), rt::zeroed!(allocator<i8>));
                    t_5.live()
                })
            };
            rt::check!(_cmp, V8_Fatal, c"names[i] == std::string(trace_object->name())");
            let _cmp =
                base_CmpEQImpl_T_T_424_16181(category_enabled_flag, *TraceObject::category_enabled_flag(trace_object));
            rt::check!(_cmp, V8_Fatal, c"category_enabled_flag == *trace_object->category_enabled_flag()");
            i = i.wrapping_add(1);
        }
        // We should only be able to retrieve the last kChunkSize + 1.
        for i in 0..TraceBufferChunk::kChunkSize {
            rt::check!(
                TraceBufferRingBuffer::GetEventByHandle(
                    ring_buffer as *mut TraceBufferRingBuffer,
                    *vector_ElementOfImplCorpusType::op_index(handles, i)
                )
                .is_null(),
                V8_Fatal,
                c"(ring_buffer->GetEventByHandle(handles[i])) == nullptr"
            );
        }
        let mut i = TraceBufferChunk::kChunkSize;
        while i < vector_ElementOfImplCorpusType::size(handles) {
            let mut trace_object: *mut TraceObject = TraceBufferRingBuffer::GetEventByHandle(
                ring_buffer as *mut TraceBufferRingBuffer,
                *vector_ElementOfImplCorpusType::op_index(handles, i),
            );
            rt::check!(!trace_object.is_null(), V8_Fatal, c"(trace_object) != nullptr");
            // The object properties should be correct.
            let _cmp = CmpEQImpl_i8_i8(b'X' as i8, TraceObject::phase(trace_object));
            rt::check!(_cmp, V8_Fatal, c"'X' == trace_object->phase()");
            let _cmp: bool = {
                rt::temp!(t_6, basic_string<i8>);
                CmpEQImpl_string_ref_string_ref((names as *mut basic_string<i8>).add(i), {
                    <basic_string<i8>>::ctor_0(t_6.p(), TraceObject::name(trace_object), rt::zeroed!(allocator<i8>));
                    t_6.live()
                })
            };
            rt::check!(_cmp, V8_Fatal, c"names[i] == std::string(trace_object->name())");
            let _cmp =
                base_CmpEQImpl_T_T_424_16181(category_enabled_flag, *TraceObject::category_enabled_flag(trace_object));
            rt::check!(_cmp, V8_Fatal, c"category_enabled_flag == *trace_object->category_enabled_flag()");
            i = i.wrapping_add(1);
        }
        // Check Flush(), that the writer wrote the last kChunkSize  1 event names.
        TraceBufferRingBuffer::Flush(ring_buffer as *mut TraceBufferRingBuffer);
        let mut events = rt::room!(vector_string);
        MockTraceWriter::events(&raw mut events, writer);
        let _events = rt::guard(&raw mut events);
        let _cmp = CmpEQImpl_usize_usize(TraceBufferChunk::kChunkSize + 1, vector_string::size(&raw const events));
        rt::check!(_cmp, V8_Fatal, c"TraceBufferChunk::kChunkSize + 1 == events.size()");
        for i in TraceBufferChunk::kChunkSize..vector_ElementOfImplCorpusType::size(handles) {
            let _cmp = CmpEQImpl_string_ref_string_ref(
                (names as *mut basic_string<i8>).add(i),
                vector_string::op_index(&raw mut events, i.wrapping_sub(TraceBufferChunk::kChunkSize)),
            );
            rt::check!(_cmp, V8_Fatal, c"names[i] == events[i - TraceBufferChunk::kChunkSize]");
        }
        if !ring_buffer.is_null() {
            ((**(ring_buffer as *const *const TraceBuffer_vtable)).delete)(ring_buffer);
        }
    }
}

pub static PlatformTracingTest_TestTraceBufferRingBuffer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestTraceBufferRingBuffer_Test_test_info_() {
    *PlatformTracingTest_TestTraceBufferRingBuffer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2b85_42b85);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTraceBufferRingBuffer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PlatformTracingTest(),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                97,
            ),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                97,
            ),
            __Cr_unique_ptr_2b85_42b85::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_TestTraceBufferRingBuffer_Test>>(
                    TestFactoryImpl::<PlatformTracingTest_TestTraceBufferRingBuffer_Test>::internal_new_b64fa(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTest_TestTraceBufferRingBuffer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

// Perfetto has an internal JSON exporter.

pub unsafe fn PopulateJSONWriter(writer: *mut TraceWriter) {
    let old_platform = V8::GetCurrentPlatform();
    let mut default_platform = NewDefaultPlatform(
        0,
        idle_task_support::kDisabled,
        in_process_stack_dumping::kDisabled,
        __Cr_unique_ptr_TracingController_f7ec3::new_157(),
        priority_mode::kDontApply,
    );
    let _default_platform = rt::guard(&raw mut default_platform);
    V8::SetPlatformForTesting(default_platform.get());
    let mut tracing = make_unique_TracingController_0();
    let _tracing = rt::guard(&raw mut tracing);
    let tracing_controller = tracing.get();
    DefaultPlatform::SetTracingController(
        default_platform.get() as *mut DefaultPlatform,
        __Cr_unique_ptr_TracingController_f7ec3::__Cr_new_T_192_5224d::<TracingController>(&raw mut tracing),
    );
    let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(1, writer);
    TracingController::Initialize(tracing_controller, ring_buffer);
    let trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
    TraceConfig::AddIncludedCategory(trace_config, c"v8-cat".as_ptr());
    TracingController::StartTracing(tracing_controller, trace_config);
    rt::local!(trace_object, TraceObject);
    TraceObject::ctor(trace_object);
    let _trace_object = rt::guard(trace_object);
    TraceObject::InitializeForTesting(
        trace_object,
        b'X' as i8,
        TracingController::GetCategoryGroupEnabled(tracing_controller, c"v8-cat".as_ptr()),
        c"Test0".as_ptr(),
        std::ptr::null::<i8>(),
        42,
        0x1234,
        0,
        std::ptr::null_mut::<*const i8>(),
        std::ptr::null::<u8>(),
        std::ptr::null::<usize>(),
        std::ptr::null_mut::<unique_ptr_ConvertableToTraceFormat>(),
        1 << 1,
        11,
        22,
        100,
        50,
        33,
        44,
    );
    ((**(writer as *const *const TraceWriter_vtable)).AppendTraceEvent)(writer, trace_object);
    TraceObject::InitializeForTesting(
        trace_object,
        b'Y' as i8,
        TracingController::GetCategoryGroupEnabled(tracing_controller, c"v8-cat".as_ptr()),
        c"Test1".as_ptr(),
        std::ptr::null::<i8>(),
        43,
        0x5678,
        0,
        std::ptr::null_mut::<*const i8>(),
        std::ptr::null::<u8>(),
        std::ptr::null::<usize>(),
        std::ptr::null_mut::<unique_ptr_ConvertableToTraceFormat>(),
        (1 << 7) | (1 << 8),
        55,
        66,
        110,
        55,
        77,
        88,
    );
    ((**(writer as *const *const TraceWriter_vtable)).AppendTraceEvent)(writer, trace_object);
    TracingController::StopTracing(tracing_controller);
    V8::SetPlatformForTesting(old_platform);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestJSONTraceWriter_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestJSONTraceWriter_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriter_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriter_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriter_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriter_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriter_Test),
    pub Setup: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestJSONTraceWriter_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestJSONTraceWriter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestJSONTraceWriter_Test_vtable {
        destroy: PlatformTracingTest_TestJSONTraceWriter_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestJSONTraceWriter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestJSONTraceWriter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestJSONTraceWriter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestJSONTraceWriter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(stream, ostringstream);
        ostringstream::ctor(stream);
        let _stream = rt::guard(stream);
        let writer = TraceWriter::CreateJSONTraceWriter(stream as *mut ostream);
        PopulateJSONWriter(writer);
        let mut trace_str = rt::room!(basic_string<i8>);
        ostringstream::str__const(&raw mut trace_str, stream);
        let _trace_str = rt::guard(&raw mut trace_str);
        rt::local!(expected_trace_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(expected_trace_str, c"{\"traceEvents\":[{\"pid\":11,\"tid\":22,\"ts\":100,\"tts\":50,\"ph\":\"X\",\"cat\":\"v8-cat\",\"name\":\"Test0\",\"dur\":33,\"tdur\":44,\"id\":\"0x2a\",\"args\":{}},{\"pid\":55,\"tid\":66,\"ts\":110,\"tts\":55,\"ph\":\"Y\",\"cat\":\"v8-cat\",\"name\":\"Test1\",\"dur\":77,\"tdur\":88,\"bind_id\":\"0x5678\",\"flow_in\":true,\"flow_out\":true,\"args\":{}}]}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _expected_trace_str = rt::guard(expected_trace_str);
        let _cmp = CmpEQImpl_string_ref_string_ref(expected_trace_str, &raw const trace_str);
        rt::check!(_cmp, V8_Fatal, c"expected_trace_str == trace_str");
    }
}

pub static PlatformTracingTest_TestJSONTraceWriter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestJSONTraceWriter_Test_test_info_() {
    *PlatformTracingTest_TestJSONTraceWriter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_67ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSONTraceWriter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PlatformTracingTest(),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_67ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_TestJSONTraceWriter_Test>>(
                    TestFactoryImpl::<PlatformTracingTest_TestJSONTraceWriter_Test>::internal_new_c5b48(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTest_TestJSONTraceWriter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test),
    pub Setup: unsafe fn(
        *mut PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_vtable {
        destroy: PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(stream, ostringstream);
        ostringstream::ctor(stream);
        let _stream = rt::guard(stream);
        let writer: *mut TraceWriter = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"customTag".as_ptr(), rt::zeroed!(allocator<i8>));
            TraceWriter::CreateJSONTraceWriter_string_ref(stream as *mut ostream, t_1.live())
        };
        PopulateJSONWriter(writer);
        let mut trace_str = rt::room!(basic_string<i8>);
        ostringstream::str__const(&raw mut trace_str, stream);
        let _trace_str = rt::guard(&raw mut trace_str);
        rt::local!(expected_trace_str, basic_string<i8>);
        <basic_string<i8>>::ctor_0(expected_trace_str, c"{\"customTag\":[{\"pid\":11,\"tid\":22,\"ts\":100,\"tts\":50,\"ph\":\"X\",\"cat\":\"v8-cat\",\"name\":\"Test0\",\"dur\":33,\"tdur\":44,\"id\":\"0x2a\",\"args\":{}},{\"pid\":55,\"tid\":66,\"ts\":110,\"tts\":55,\"ph\":\"Y\",\"cat\":\"v8-cat\",\"name\":\"Test1\",\"dur\":77,\"tdur\":88,\"bind_id\":\"0x5678\",\"flow_in\":true,\"flow_out\":true,\"args\":{}}]}".as_ptr(), rt::zeroed!(allocator<i8>));
        let _expected_trace_str = rt::guard(expected_trace_str);
        let _cmp = CmpEQImpl_string_ref_string_ref(expected_trace_str, &raw const trace_str);
        rt::check!(_cmp, V8_Fatal, c"expected_trace_str == trace_str");
    }
}

pub static PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_test_info_() {
    *PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a02);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestJSONTraceWriterWithCustomtag".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PlatformTracingTest(),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_0a02::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test>,
                >(TestFactoryImpl::<
                    PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test,
                >::internal_new_121ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTest_TestJSONTraceWriterWithCustomtag_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

pub unsafe fn GetJSONStrings(
    ret_: *mut vector_string,
    str_: *const basic_string<i8>,
    param: *const basic_string<i8>,
    start_delim: *const basic_string<i8>,
    end_delim: *const basic_string<i8>,
) {
    let mut pos = <basic_string<i8>>::find_string_ref(str_, param, 0);
    while pos != usize::MAX {
        let start_pos = <basic_string<i8>>::find_string_ref(
            str_,
            start_delim,
            pos.wrapping_add(<basic_string<i8>>::__Cr_length_const_f9999(param)),
        );
        let end_pos = <basic_string<i8>>::find_string_ref(str_, end_delim, start_pos.wrapping_add(1));
        let _cmp = CmpNEImpl_usize_usize(start_pos, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"start_pos != std::string::npos");
        let _cmp = CmpNEImpl_usize_usize(end_pos, usize::MAX);
        rt::check!(_cmp, V8_Fatal, c"end_pos != std::string::npos");
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_substr_usize_usize_const_bd081(
                t_1.p(),
                str_,
                start_pos.wrapping_add(1),
                end_pos.wrapping_sub(start_pos).wrapping_sub(1),
            );
            vector_string::__Cr_push_back_string_ref_206d1(ret_, t_1.live());
        }
        pos = <basic_string<i8>>::find_string_ref(str_, param, pos.wrapping_add(1));
    }
}

// With Perfetto the tracing controller doesn't observe events.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTracingController_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTracingController_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestTracingController_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestTracingController_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestTracingController_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestTracingController_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestTracingController_Test),
    pub Setup:
        unsafe fn(*mut PlatformTracingTest_TestTracingController_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestTracingController_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestTracingController_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestTracingController_Test_vtable {
        destroy: PlatformTracingTest_TestTracingController_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestTracingController_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestTracingController_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestTracingController_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestTracingController_Test_VTABLE.0.0.slots as *const rt::Table;
        // With Perfetto the tracing controller doesn't observe events.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let old_platform = V8::GetCurrentPlatform();
        let mut default_platform = NewDefaultPlatform(
            0,
            idle_task_support::kDisabled,
            in_process_stack_dumping::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _default_platform = rt::guard(&raw mut default_platform);
        V8::SetPlatformForTesting(default_platform.get());
        let mut tracing = make_unique_TracingController_0();
        let _tracing = rt::guard(&raw mut tracing);
        let tracing_controller = tracing.get();
        DefaultPlatform::SetTracingController(
            default_platform.get() as *mut DefaultPlatform,
            __Cr_unique_ptr_TracingController_f7ec3::__Cr_new_T_192_5224d::<TracingController>(&raw mut tracing),
        );
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(1, writer as *mut TraceWriter);
        TracingController::Initialize(tracing_controller, ring_buffer);
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::AddIncludedCategory(trace_config, c"v8".as_ptr());
        TracingController::StartTracing(tracing_controller, trace_config);
        let mut trace_event_unique_category_group_enabled251 = Acquire_Load_isize(
            PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic251.p(),
        ) as usize as *const u8;
        if trace_event_unique_category_group_enabled251.is_null() {
            let this_3 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled251 = ((**(this_3 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_3, c"v8".as_ptr()
            );
            Release_Store_isize(
                PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic251.p(),
                trace_event_unique_category_group_enabled251 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer251 = ScopedTracer::new();
        let _trace_event_unique_tracer251 = rt::guard(&raw mut trace_event_unique_tracer251);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled251 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled251,
                c"v8.Test".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer251,
                trace_event_unique_category_group_enabled251,
                c"v8.Test".as_ptr(),
                h,
            );
        }
        // cat category is not included in default config
        let mut trace_event_unique_category_group_enabled253 = Acquire_Load_isize(
            PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic253.p(),
        ) as usize as *const u8;
        if trace_event_unique_category_group_enabled253.is_null() {
            let this_4 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled253 = ((**(this_4 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_4, c"cat".as_ptr()
            );
            Release_Store_isize(
                PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic253.p(),
                trace_event_unique_category_group_enabled253 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer253 = ScopedTracer::new();
        let _trace_event_unique_tracer253 = rt::guard(&raw mut trace_event_unique_tracer253);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled253 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled253,
                c"v8.Test2".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer253,
                trace_event_unique_category_group_enabled253,
                c"v8.Test2".as_ptr(),
                h,
            );
        }
        let mut trace_event_unique_category_group_enabled254 = Acquire_Load_isize(
            PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic254.p(),
        ) as usize as *const u8;
        if trace_event_unique_category_group_enabled254.is_null() {
            let this_5 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled254 = ((**(this_5 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_5, c"v8".as_ptr()
            );
            Release_Store_isize(
                PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic254.p(),
                trace_event_unique_category_group_enabled254 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer254 = ScopedTracer::new();
        let _trace_event_unique_tracer254 = rt::guard(&raw mut trace_event_unique_tracer254);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled254 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled254,
                c"v8.Test3".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer254,
                trace_event_unique_category_group_enabled254,
                c"v8.Test3".as_ptr(),
                h,
            );
        }
        TracingController::StopTracing(tracing_controller);
        let _cmp: bool = {
            rt::temp!(t_6, vector_string);
            MockTraceWriter::events(t_6.p(), writer);
            CmpEQImpl_usize(2, vector_string::size(t_6.live()))
        };
        rt::check!(_cmp, V8_Fatal, c"2u == writer->events().size()");
        let _cmp: bool = {
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, vector_string);
            <basic_string<i8>>::ctor_0(t_7.p(), c"v8.Test".as_ptr(), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(
                t_7.live(),
                vector_string::op_index(
                    {
                        MockTraceWriter::events(t_8.p(), writer);
                        t_8.live()
                    },
                    0,
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(\"v8.Test\") == writer->events()[0]");
        let _cmp: bool = {
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, vector_string);
            <basic_string<i8>>::ctor_0(t_9.p(), c"v8.Test3".as_ptr(), rt::zeroed!(allocator<i8>));
            CmpEQImpl_string_ref_string_ref(
                t_9.live(),
                vector_string::op_index(
                    {
                        MockTraceWriter::events(t_10.p(), writer);
                        t_10.live()
                    },
                    1,
                ),
            )
        };
        rt::check!(_cmp, V8_Fatal, c"std::string(\"v8.Test3\") == writer->events()[1]");
        V8::SetPlatformForTesting(old_platform);
    }
}

pub static PlatformTracingTest_TestTracingController_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestTracingController_Test_test_info_() {
    *PlatformTracingTest_TestTracingController_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_514d_091c223b460d514d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingController".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PlatformTracingTest(),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                232,
            ),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                232,
            ),
            __Cr_unique_ptr_514d_091c223b460d514d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_TestTracingController_Test>>(
                    TestFactoryImpl::<PlatformTracingTest_TestTracingController_Test>::internal_new_eb178(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTest_TestTracingController_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

pub static PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic251: rt::Global<isize> =
    rt::Global::new(0);

/// cat category is not included in default config
pub static PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic253: rt::Global<isize> =
    rt::Global::new(0);

pub static PlatformTracingTest_TestTracingController_Test_TestBody_trace_event_unique_atomic254: rt::Global<isize> =
    rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test),
    pub Setup: unsafe fn(
        *mut PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_vtable {
        destroy: PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(stream, ostringstream);
        ostringstream::ctor(stream);
        let _stream = rt::guard(stream);
        rt::local!(perfetto_stream, ostringstream);
        ostringstream::ctor(perfetto_stream);
        let _perfetto_stream = rt::guard(perfetto_stream);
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
        rt::local!(mm, basic_string<i8>);
        <basic_string<i8>>::ctor_0(mm, c"INIT".as_ptr(), rt::zeroed!(allocator<i8>));
        let _mm = rt::guard(mm);
        rt::local!(mmm, basic_string<i8>);
        <basic_string<i8>>::ctor_0(mmm, c"\"INIT\"".as_ptr(), rt::zeroed!(allocator<i8>));
        let _mmm = rt::guard(mmm);
        // Create a scope for the tracing controller to terminate the trace writer.
        {
            let old_platform = V8::GetCurrentPlatform();
            let mut default_platform = NewDefaultPlatform(
                0,
                idle_task_support::kDisabled,
                in_process_stack_dumping::kDisabled,
                __Cr_unique_ptr_TracingController_f7ec3::new_157(),
                priority_mode::kDontApply,
            );
            let _default_platform = rt::guard(&raw mut default_platform);
            V8::SetPlatformForTesting(default_platform.get());
            let mut tracing = make_unique_TracingController_0();
            let _tracing = rt::guard(&raw mut tracing);
            let tracing_controller = tracing.get();
            DefaultPlatform::SetTracingController(
                default_platform.get() as *mut DefaultPlatform,
                __Cr_unique_ptr_TracingController_f7ec3::__Cr_new_T_192_5224d::<TracingController>(&raw mut tracing),
            );
            let writer = TraceWriter::CreateJSONTraceWriter(stream as *mut ostream);
            let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(1, writer);
            TracingController::Initialize(tracing_controller, ring_buffer);
            let trace_config =
                rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
            TraceConfig::AddIncludedCategory(trace_config, c"v8".as_ptr());
            TracingController::StartTracing(tracing_controller, trace_config);
            {
                let mut trace_event_unique_category_group_enabled308 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic308.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled308.is_null() {
                    let this_2 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled308 = ((**(this_2
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_2, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic308.p(), trace_event_unique_category_group_enabled308 as usize as isize);
                }
                let mut trace_event_unique_tracer308 = ScopedTracer::new();
                let _trace_event_unique_tracer308 = rt::guard(&raw mut trace_event_unique_tracer308);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled308 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_usize_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled308,
                        c"v8.Test.aa".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"aa".as_ptr(),
                        aa,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer308,
                        trace_event_unique_category_group_enabled308,
                        c"v8.Test.aa".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled309 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic309.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled309.is_null() {
                    let this_3 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled309 = ((**(this_3
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_3, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic309.p(), trace_event_unique_category_group_enabled309 as usize as isize);
                }
                let mut trace_event_unique_tracer309 = ScopedTracer::new();
                let _trace_event_unique_tracer309 = rt::guard(&raw mut trace_event_unique_tracer309);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled309 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_u32_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled309,
                        c"v8.Test.bb".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"bb".as_ptr(),
                        bb,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer309,
                        trace_event_unique_category_group_enabled309,
                        c"v8.Test.bb".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled310 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic310.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled310.is_null() {
                    let this_4 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled310 = ((**(this_4
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_4, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic310.p(), trace_event_unique_category_group_enabled310 as usize as isize);
                }
                let mut trace_event_unique_tracer310 = ScopedTracer::new();
                let _trace_event_unique_tracer310 = rt::guard(&raw mut trace_event_unique_tracer310);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled310 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_u16_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled310,
                        c"v8.Test.cc".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"cc".as_ptr(),
                        cc,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer310,
                        trace_event_unique_category_group_enabled310,
                        c"v8.Test.cc".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled311 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic311.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled311.is_null() {
                    let this_5 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled311 = ((**(this_5
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_5, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic311.p(), trace_event_unique_category_group_enabled311 as usize as isize);
                }
                let mut trace_event_unique_tracer311 = ScopedTracer::new();
                let _trace_event_unique_tracer311 = rt::guard(&raw mut trace_event_unique_tracer311);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled311 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_u8_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled311,
                        c"v8.Test.dd".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"dd".as_ptr(),
                        dd,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer311,
                        trace_event_unique_category_group_enabled311,
                        c"v8.Test.dd".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled312 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic312.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled312.is_null() {
                    let this_6 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled312 = ((**(this_6
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_6, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic312.p(), trace_event_unique_category_group_enabled312 as usize as isize);
                }
                let mut trace_event_unique_tracer312 = ScopedTracer::new();
                let _trace_event_unique_tracer312 = rt::guard(&raw mut trace_event_unique_tracer312);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled312 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_isize_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled312,
                        c"v8.Test.ee".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"ee".as_ptr(),
                        ee,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer312,
                        trace_event_unique_category_group_enabled312,
                        c"v8.Test.ee".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled313 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic313.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled313.is_null() {
                    let this_7 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled313 = ((**(this_7
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_7, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic313.p(), trace_event_unique_category_group_enabled313 as usize as isize);
                }
                let mut trace_event_unique_tracer313 = ScopedTracer::new();
                let _trace_event_unique_tracer313 = rt::guard(&raw mut trace_event_unique_tracer313);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled313 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_i8_ptr(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled313,
                        c"v8.Test.ff".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"ff".as_ptr(),
                        ff,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer313,
                        trace_event_unique_category_group_enabled313,
                        c"v8.Test.ff".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled314 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic314.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled314.is_null() {
                    let this_8 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled314 = ((**(this_8
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_8, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic314.p(), trace_event_unique_category_group_enabled314 as usize as isize);
                }
                let mut trace_event_unique_tracer314 = ScopedTracer::new();
                let _trace_event_unique_tracer314 = rt::guard(&raw mut trace_event_unique_tracer314);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled314 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_i16_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled314,
                        c"v8.Test.gg".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"gg".as_ptr(),
                        gg,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer314,
                        trace_event_unique_category_group_enabled314,
                        c"v8.Test.gg".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled315 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic315.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled315.is_null() {
                    let this_9 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled315 = ((**(this_9
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_9, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic315.p(), trace_event_unique_category_group_enabled315 as usize as isize);
                }
                let mut trace_event_unique_tracer315 = ScopedTracer::new();
                let _trace_event_unique_tracer315 = rt::guard(&raw mut trace_event_unique_tracer315);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled315 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_i8_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled315,
                        c"v8.Test.hh".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"hh".as_ptr(),
                        hh,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer315,
                        trace_event_unique_category_group_enabled315,
                        c"v8.Test.hh".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled316 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic316.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled316.is_null() {
                    let this_10 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled316 = ((**(this_10
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_10, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic316.p(), trace_event_unique_category_group_enabled316 as usize as isize);
                }
                let mut trace_event_unique_tracer316 = ScopedTracer::new();
                let _trace_event_unique_tracer316 = rt::guard(&raw mut trace_event_unique_tracer316);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled316 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_bool_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled316,
                        c"v8.Test.ii".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"ii1".as_ptr(),
                        ii1,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer316,
                        trace_event_unique_category_group_enabled316,
                        c"v8.Test.ii".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled317 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic317.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled317.is_null() {
                    let this_11 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled317 = ((**(this_11
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_11, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic317.p(), trace_event_unique_category_group_enabled317 as usize as isize);
                }
                let mut trace_event_unique_tracer317 = ScopedTracer::new();
                let _trace_event_unique_tracer317 = rt::guard(&raw mut trace_event_unique_tracer317);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled317 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_bool_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled317,
                        c"v8.Test.ii".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"ii2".as_ptr(),
                        ii2,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer317,
                        trace_event_unique_category_group_enabled317,
                        c"v8.Test.ii".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled318 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic318.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled318.is_null() {
                    let this_12 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled318 = ((**(this_12
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_12, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic318.p(), trace_event_unique_category_group_enabled318 as usize as isize);
                }
                let mut trace_event_unique_tracer318 = ScopedTracer::new();
                let _trace_event_unique_tracer318 = rt::guard(&raw mut trace_event_unique_tracer318);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled318 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_f64_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled318,
                        c"v8.Test.jj1".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"jj1".as_ptr(),
                        jj1,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer318,
                        trace_event_unique_category_group_enabled318,
                        c"v8.Test.jj1".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled319 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic319.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled319.is_null() {
                    let this_13 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled319 = ((**(this_13
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_13, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic319.p(), trace_event_unique_category_group_enabled319 as usize as isize);
                }
                let mut trace_event_unique_tracer319 = ScopedTracer::new();
                let _trace_event_unique_tracer319 = rt::guard(&raw mut trace_event_unique_tracer319);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled319 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_f64_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled319,
                        c"v8.Test.jj2".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"jj2".as_ptr(),
                        jj2,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer319,
                        trace_event_unique_category_group_enabled319,
                        c"v8.Test.jj2".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled320 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic320.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled320.is_null() {
                    let this_14 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled320 = ((**(this_14
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_14, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic320.p(), trace_event_unique_category_group_enabled320 as usize as isize);
                }
                let mut trace_event_unique_tracer320 = ScopedTracer::new();
                let _trace_event_unique_tracer320 = rt::guard(&raw mut trace_event_unique_tracer320);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled320 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_f64_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled320,
                        c"v8.Test.jj3".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"jj3".as_ptr(),
                        jj3,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer320,
                        trace_event_unique_category_group_enabled320,
                        c"v8.Test.jj3".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled321 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic321.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled321.is_null() {
                    let this_15 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled321 = ((**(this_15
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_15, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic321.p(), trace_event_unique_category_group_enabled321 as usize as isize);
                }
                let mut trace_event_unique_tracer321 = ScopedTracer::new();
                let _trace_event_unique_tracer321 = rt::guard(&raw mut trace_event_unique_tracer321);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled321 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_f64_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled321,
                        c"v8.Test.jj4".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"jj4".as_ptr(),
                        jj4,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer321,
                        trace_event_unique_category_group_enabled321,
                        c"v8.Test.jj4".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled322 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic322.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled322.is_null() {
                    let this_16 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled322 = ((**(this_16
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_16, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic322.p(), trace_event_unique_category_group_enabled322 as usize as isize);
                }
                let mut trace_event_unique_tracer322 = ScopedTracer::new();
                let _trace_event_unique_tracer322 = rt::guard(&raw mut trace_event_unique_tracer322);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled322 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_f64_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled322,
                        c"v8.Test.jj5".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"jj5".as_ptr(),
                        jj5,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer322,
                        trace_event_unique_category_group_enabled322,
                        c"v8.Test.jj5".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled323 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic323.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled323.is_null() {
                    let this_17 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled323 = ((**(this_17
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_17, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic323.p(), trace_event_unique_category_group_enabled323 as usize as isize);
                }
                let mut trace_event_unique_tracer323 = ScopedTracer::new();
                let _trace_event_unique_tracer323 = rt::guard(&raw mut trace_event_unique_tracer323);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled323 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_void_ptr_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled323,
                        c"v8.Test.kk".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"kk".as_ptr(),
                        kk,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer323,
                        trace_event_unique_category_group_enabled323,
                        c"v8.Test.kk".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled324 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic324.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled324.is_null() {
                    let this_18 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled324 = ((**(this_18
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_18, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic324.p(), trace_event_unique_category_group_enabled324 as usize as isize);
                }
                let mut trace_event_unique_tracer324 = ScopedTracer::new();
                let _trace_event_unique_tracer324 = rt::guard(&raw mut trace_event_unique_tracer324);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled324 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_i8_ptr_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled324,
                        c"v8.Test.ll".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"ll".as_ptr(),
                        ll,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer324,
                        trace_event_unique_category_group_enabled324,
                        c"v8.Test.ll".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled325 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic325.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled325.is_null() {
                    let this_19 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled325 = ((**(this_19
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_19, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic325.p(), trace_event_unique_category_group_enabled325 as usize as isize);
                }
                let mut trace_event_unique_tracer325 = ScopedTracer::new();
                let _trace_event_unique_tracer325 = rt::guard(&raw mut trace_event_unique_tracer325);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled325 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_TraceStringWithCopy(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled325,
                        c"v8.Test.mm".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"mm".as_ptr(),
                        &mut TraceStringWithCopy::new(<basic_string<i8>>::__Cr_c_str_const_e0295(mmm)),
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer325,
                        trace_event_unique_category_group_enabled325,
                        c"v8.Test.mm".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled327 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic327.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled327.is_null() {
                    let this_20 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled327 = ((**(this_20
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_20, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic327.p(), trace_event_unique_category_group_enabled327 as usize as isize);
                }
                let mut trace_event_unique_tracer327 = ScopedTracer::new();
                let _trace_event_unique_tracer327 = rt::guard(&raw mut trace_event_unique_tracer327);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled327 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_usize_ref_i8_ptr_ref(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled327,
                        c"v8.Test2.1".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"aa".as_ptr(),
                        aa,
                        c"ll".as_ptr(),
                        &raw mut ll,
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer327,
                        trace_event_unique_category_group_enabled327,
                        c"v8.Test2.1".as_ptr(),
                        h,
                    );
                }
                let mut trace_event_unique_category_group_enabled329 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic329.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled329.is_null() {
                    let this_21 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled329 = ((**(this_21
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_21, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic329.p(), trace_event_unique_category_group_enabled329 as usize as isize);
                }
                let mut trace_event_unique_tracer329 = ScopedTracer::new();
                let _trace_event_unique_tracer329 = rt::guard(&raw mut trace_event_unique_tracer329);
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled329 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    let h = AddTraceEvent_8de4(
                        b'X' as i8,
                        trace_event_unique_category_group_enabled329,
                        c"v8.Test2.2".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0,
                        c"mm1".as_ptr(),
                        &mut TraceStringWithCopy::new(<basic_string<i8>>::__Cr_c_str_const_e0295(mm)),
                        c"mm2".as_ptr(),
                        &mut TraceStringWithCopy::new(<basic_string<i8>>::__Cr_c_str_const_e0295(mmm)),
                    );
                    ScopedTracer::Initialize(
                        &raw mut trace_event_unique_tracer329,
                        trace_event_unique_category_group_enabled329,
                        c"v8.Test2.2".as_ptr(),
                        h,
                    );
                }
                // Check copies are correct.
                let mut trace_event_unique_category_group_enabled332 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic332.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled332.is_null() {
                    let this_22 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled332 = ((**(this_22
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_22, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic332.p(), trace_event_unique_category_group_enabled332 as usize as isize);
                }
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled332 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    AddTraceEvent(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled332,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(mm),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        (1 << 0) | (2 << 2),
                    );
                }
                let mut trace_event_unique_category_group_enabled334 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic334.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled334.is_null() {
                    let this_23 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled334 = ((**(this_23
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_23, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic334.p(), trace_event_unique_category_group_enabled334 as usize as isize);
                }
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled334 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    AddTraceEvent_const_i8_ptr_const_i8_ptr(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled334,
                        <basic_string<i8>>::__Cr_c_str_const_e0295(mm),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        (1 << 0) | (2 << 2),
                        c"mm1".as_ptr(),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(mm),
                        c"mm2".as_ptr(),
                        &mut <basic_string<i8>>::__Cr_c_str_const_e0295(mmm),
                    );
                }
                <basic_string<i8>>::op_assign_i8_ptr(mm, c"CHANGED".as_ptr());
                <basic_string<i8>>::op_assign_i8_ptr(mmm, c"CHANGED".as_ptr());
                let mut trace_event_unique_category_group_enabled339 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic339.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled339.is_null() {
                    let this_24 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled339 = ((**(this_24
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_24, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic339.p(), trace_event_unique_category_group_enabled339 as usize as isize);
                }
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled339 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    AddTraceEvent_ConvertableToTraceFormatMock_ptr(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled339,
                        c"v8.Test".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
                        0 | (2 << 2),
                        c"a1".as_ptr(),
                        rt::new_at(
                            rt::operator_new(size_of::<ConvertableToTraceFormatMock>())
                                as *mut ConvertableToTraceFormatMock,
                            ConvertableToTraceFormatMock::new(42),
                        ),
                    );
                }
                let mut trace_event_arg = unique_ptr_ConvertableToTraceFormatMock::new_165(rt::new_at(
                    rt::operator_new(size_of::<ConvertableToTraceFormatMock>()) as *mut ConvertableToTraceFormatMock,
                    ConvertableToTraceFormatMock::new(42),
                ));
                let _trace_event_arg = rt::guard(&raw mut trace_event_arg);
                let mut trace_event_unique_category_group_enabled344 = Acquire_Load_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic344.p()) as usize as *const u8;
                if trace_event_unique_category_group_enabled344.is_null() {
                    let this_27 = TraceEventHelper::GetTracingController();
                    trace_event_unique_category_group_enabled344 = ((**(this_27
                        as *const *const TracingController_vtable))
                        .GetCategoryGroupEnabled)(
                        this_27, c"v8".as_ptr()
                    );
                    Release_Store_isize(PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic344.p(), trace_event_unique_category_group_enabled344 as usize as isize);
                }
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled344 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    AddTraceEvent_4b5f(
                        b'I' as i8,
                        trace_event_unique_category_group_enabled344,
                        c"v8.Test".as_ptr(),
                        std::ptr::null::<i8>(),
                        kNoId,
                        kNoId,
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
            TracingController::StopTracing(tracing_controller);
            V8::SetPlatformForTesting(old_platform);
        }
        let mut trace_str = rt::room!(basic_string<i8>);
        ostringstream::str__const(&raw mut trace_str, stream);
        let _trace_str = rt::guard(&raw mut trace_str);
        let mut all_args = vector_string::new();
        let _all_args = rt::guard(&raw mut all_args);
        let mut all_names = vector_string::new();
        let _all_names = rt::guard(&raw mut all_names);
        let mut all_cats = vector_string::new();
        let _all_cats = rt::guard(&raw mut all_cats);
        {
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            rt::temp!(t_31, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_29.p(), c"\"args\"".as_ptr(), rt::zeroed!(allocator<i8>));
            GetJSONStrings(
                &raw mut all_args,
                &raw const trace_str,
                t_29.live(),
                {
                    <basic_string<i8>>::ctor_0(t_30.p(), c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_30.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_31.p(), c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_31.live()
                },
            );
        }
        {
            rt::temp!(t_32, basic_string<i8>);
            rt::temp!(t_33, basic_string<i8>);
            rt::temp!(t_34, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_32.p(), c"\"name\"".as_ptr(), rt::zeroed!(allocator<i8>));
            GetJSONStrings(
                &raw mut all_names,
                &raw const trace_str,
                t_32.live(),
                {
                    <basic_string<i8>>::ctor_0(t_33.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_33.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_34.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_34.live()
                },
            );
        }
        {
            rt::temp!(t_35, basic_string<i8>);
            rt::temp!(t_36, basic_string<i8>);
            rt::temp!(t_37, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_35.p(), c"\"cat\"".as_ptr(), rt::zeroed!(allocator<i8>));
            GetJSONStrings(
                &raw mut all_cats,
                &raw const trace_str,
                t_35.live(),
                {
                    <basic_string<i8>>::ctor_0(t_36.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_36.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_37.p(), c"\"".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_37.live()
                },
            );
        }
        let _cmp = CmpEQImpl_usize_u32(vector_string::size(&raw const all_args), 24);
        rt::check!(_cmp, V8_Fatal, c"all_args.size() == 24u");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 0), c"\"aa\":11".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[0] == \"\\\"aa\\\":11\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 1), c"\"bb\":22".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[1] == \"\\\"bb\\\":22\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 2), c"\"cc\":33".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[2] == \"\\\"cc\\\":33\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 3), c"\"dd\":44".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[3] == \"\\\"dd\\\":44\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 4), c"\"ee\":-55".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[4] == \"\\\"ee\\\":-55\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 5), c"\"ff\":-66".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[5] == \"\\\"ff\\\":-66\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 6), c"\"gg\":-77".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[6] == \"\\\"gg\\\":-77\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 7), c"\"hh\":-88".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[7] == \"\\\"hh\\\":-88\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 8), c"\"ii1\":true".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[8] == \"\\\"ii1\\\":true\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 9), c"\"ii2\":false".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[9] == \"\\\"ii2\\\":false\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_args, 10), c"\"jj1\":99.0".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_args[10] == \"\\\"jj1\\\":99.0\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 11),
            c"\"jj2\":1e+100".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[11] == \"\\\"jj2\\\":1e+100\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 12),
            c"\"jj3\":\"NaN\"".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[12] == \"\\\"jj3\\\":\\\"NaN\\\"\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 13),
            c"\"jj4\":\"Infinity\"".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[13] == \"\\\"jj4\\\":\\\"Infinity\\\"\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 14),
            c"\"jj5\":\"-Infinity\"".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[14] == \"\\\"jj5\\\":\\\"-Infinity\\\"\"");
        rt::local!(pointer_stream, ostringstream);
        ostringstream::ctor(pointer_stream);
        let _pointer_stream = rt::guard(pointer_stream);
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_void_ptr(
                op_shl_char_traits_i8_i8_ptr(pointer_stream as *mut ostream, c"\"kk\":\"".as_ptr()),
                &raw mut aa as *const rt::c_void,
            ),
            c"\"".as_ptr(),
        );
        let _cmp: bool = {
            rt::temp!(t_38, basic_string<i8>);
            CmpEQImpl_string_ref_string_ref(vector_string::op_index(&raw mut all_args, 15), {
                ostringstream::str__const(t_38.p(), pointer_stream);
                t_38.live()
            })
        };
        rt::check!(_cmp, V8_Fatal, c"all_args[15] == pointer_stream.str()");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 16),
            c"\"ll\":\"100\"".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[16] == \"\\\"ll\\\":\\\"100\\\"\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 17),
            c"\"mm\":\"\\\"INIT\\\"\"".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[17] == \"\\\"mm\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\"");
        let _cmp =
            CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_names, 18), c"v8.Test2.1".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_names[18] == \"v8.Test2.1\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 18),
            c"\"aa\":11,\"ll\":\"100\"".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[18] == \"\\\"aa\\\":11,\\\"ll\\\":\\\"100\\\"\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 19),
            c"\"mm1\":\"INIT\",\"mm2\":\"\\\"INIT\\\"\"".as_ptr(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"all_args[19] == \"\\\"mm1\\\":\\\"INIT\\\",\\\"mm2\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_names, 20), c"INIT".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_names[20] == \"INIT\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(vector_string::op_index(&raw mut all_names, 21), c"INIT".as_ptr());
        rt::check!(_cmp, V8_Fatal, c"all_names[21] == \"INIT\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 21),
            c"\"mm1\":\"INIT\",\"mm2\":\"\\\"INIT\\\"\"".as_ptr(),
        );
        rt::check!(
            _cmp,
            V8_Fatal,
            c"all_args[21] == \"\\\"mm1\\\":\\\"INIT\\\",\\\"mm2\\\":\\\"\\\\\\\"INIT\\\\\\\"\\\"\""
        );
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 22),
            c"\"a1\":[42,42]".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[22] == \"\\\"a1\\\":[42,42]\"");
        let _cmp = CmpEQImpl_string_ref_const_i8_ptr(
            vector_string::op_index(&raw mut all_args, 23),
            c"\"a1\":[42,42],\"a2\":[123,123]".as_ptr(),
        );
        rt::check!(_cmp, V8_Fatal, c"all_args[23] == \"\\\"a1\\\":[42,42],\\\"a2\\\":[123,123]\"");
    }
}

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_test_info_() {
    *PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6deb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestTracingControllerMultipleArgsAndCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PlatformTracingTest(),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                264,
            ),
            unique_ptr_6deb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test>,
                >(TestFactoryImpl::<
                    PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test,
                >::internal_new_3fcbe());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic308:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic309:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic310:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic311:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic312:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic313:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic314:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic315:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic316:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic317:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic318:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic319:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic320:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic321:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic322:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic323:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic324:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic325:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic327:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic329:
    rt::Global<isize> = rt::Global::new(0);

/// Check copies are correct.
pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic332:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic334:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic339:
    rt::Global<isize> = rt::Global::new(0);

pub static PlatformTracingTest_TestTracingControllerMultipleArgsAndCopy_Test_TestBody_trace_event_unique_atomic344:
    rt::Global<isize> = rt::Global::new(0);

// In Perfetto build there are no TracingObservers. Instead the code relies on
// TrackEventSessionObserver to track tracing sessions, which is tested
// upstream.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserverImpl {
    pub base: TracingController_TraceStateObserver,
    pub enabled_count: i32,
    pub disabled_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceStateObserverImpl_vtable {
    pub destroy: unsafe fn(*mut TraceStateObserverImpl),
    pub delete: unsafe fn(*mut TraceStateObserverImpl),
    pub OnTraceEnabled: unsafe fn(*mut TraceStateObserverImpl),
    pub OnTraceDisabled: unsafe fn(*mut TraceStateObserverImpl),
}

pub static TraceStateObserverImpl_VTABLE: rt::Const<(rt::VTable<TraceStateObserverImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceStateObserverImpl_vtable {
            destroy: TraceStateObserverImpl::dtor,
            delete: |p0| unsafe {
                TraceStateObserverImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTraceEnabled: TraceStateObserverImpl::OnTraceEnabled,
            OnTraceDisabled: TraceStateObserverImpl::OnTraceDisabled,
        },
    },));

impl TraceStateObserverImpl {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TracingController_TraceStateObserver::new(), enabled_count: 0, disabled_count: 0 };
        this.base.vptr = &raw const TraceStateObserverImpl_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TracingController_TraceStateObserver::dtor(this as *mut TracingController_TraceStateObserver);
    }

    #[inline]
    pub unsafe fn OnTraceEnabled(this: *mut Self) { (*this).enabled_count = (*this).enabled_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn OnTraceDisabled(this: *mut Self) { (*this).disabled_count = (*this).disabled_count.wrapping_add(1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TracingObservers_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_TracingObservers_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_TracingObservers_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_TracingObservers_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_TracingObservers_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_TracingObservers_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_TracingObservers_Test),
    pub Setup: unsafe fn(*mut PlatformTracingTest_TracingObservers_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_TracingObservers_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_TracingObservers_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_TracingObservers_Test_vtable {
        destroy: PlatformTracingTest_TracingObservers_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_TracingObservers_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_TracingObservers_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_TracingObservers_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_TracingObservers_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let old_platform = V8::GetCurrentPlatform();
        let mut default_platform = NewDefaultPlatform(
            0,
            idle_task_support::kDisabled,
            in_process_stack_dumping::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _default_platform = rt::guard(&raw mut default_platform);
        V8::SetPlatformForTesting(default_platform.get());
        let mut tracing = make_unique_TracingController_0();
        let _tracing = rt::guard(&raw mut tracing);
        let tracing_controller = tracing.get();
        DefaultPlatform::SetTracingController(
            default_platform.get() as *mut DefaultPlatform,
            __Cr_unique_ptr_TracingController_f7ec3::__Cr_new_T_192_5224d::<TracingController>(&raw mut tracing),
        );
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(1, writer as *mut TraceWriter);
        TracingController::Initialize(tracing_controller, ring_buffer);
        let mut trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::AddIncludedCategory(trace_config, c"v8".as_ptr());
        let mut observer = TraceStateObserverImpl::new();
        TracingController::AddTraceStateObserver(
            tracing_controller,
            &raw mut observer as *mut TracingController_TraceStateObserver,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, observer.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"0 == observer.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, observer.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"0 == observer.disabled_count");
        TracingController::StartTracing(tracing_controller, trace_config);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, observer.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"0 == observer.disabled_count");
        let mut observer2 = TraceStateObserverImpl::new();
        TracingController::AddTraceStateObserver(
            tracing_controller,
            &raw mut observer2 as *mut TracingController_TraceStateObserver,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer2.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer2.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, observer2.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"0 == observer2.disabled_count");
        TracingController::RemoveTraceStateObserver(
            tracing_controller,
            &raw mut observer2 as *mut TracingController_TraceStateObserver,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer2.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer2.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, observer2.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"0 == observer2.disabled_count");
        TracingController::StopTracing(tracing_controller);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.disabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer2.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer2.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, observer2.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"0 == observer2.disabled_count");
        TracingController::RemoveTraceStateObserver(
            tracing_controller,
            &raw mut observer as *mut TracingController_TraceStateObserver,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.disabled_count");
        trace_config = rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TracingController::StartTracing(tracing_controller, trace_config);
        TracingController::StopTracing(tracing_controller);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.enabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.enabled_count");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, observer.disabled_count);
        rt::check!(_cmp, V8_Fatal, c"1 == observer.disabled_count");
        V8::SetPlatformForTesting(old_platform);
    }
}

pub static PlatformTracingTest_TracingObservers_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_TracingObservers_Test_test_info_() {
    *PlatformTracingTest_TracingObservers_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_98f2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"TracingObservers".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_PlatformTracingTest(),
                SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                    410,
                ),
                SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                    410,
                ),
                unique_ptr_98f2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_TracingObservers_Test>>(
                        TestFactoryImpl::<PlatformTracingTest_TracingObservers_Test>::internal_new_e136a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl PlatformTracingTest_TracingObservers_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

// With Perfetto the tracing controller doesn't observe events.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWritingThread {
    pub base: Thread,
    pub stopped_: __Cr_atomic_d82f7<bool>,
    pub tracing_controller_: *mut TracingController,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceWritingThread_vtable {
    pub destroy: unsafe fn(*mut TraceWritingThread),
    pub delete: unsafe fn(*mut TraceWritingThread),
    pub Run: unsafe fn(*mut TraceWritingThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut TraceWritingThread),
    pub Dispatch: unsafe fn(*mut TraceWritingThread),
}

impl rt::Destroy for TraceWritingThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut TraceWritingThread) { TraceWritingThread::dtor(this) }
}

pub static TraceWritingThread_VTABLE: rt::Const<(rt::VTable<TraceWritingThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TraceWritingThread_vtable {
            destroy: TraceWritingThread::dtor,
            delete: |p0| unsafe {
                TraceWritingThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: TraceWritingThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl TraceWritingThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, tracing_controller: *mut TracingController) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"TraceWritingThread".as_ptr(), 0));
        (*this).base.vptr = &raw const TraceWritingThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).stopped_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(false);
        (*this).tracing_controller_ = tracing_controller;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).stopped_.base,
            memory_order_seq_cst,
        ) {
            let mut trace_event_unique_category_group_enabled485 =
                Acquire_Load_isize(TraceWritingThread_Run_trace_event_unique_atomic485.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled485.is_null() {
                let this_1 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled485 = ((**(this_1 as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_1, c"v8".as_ptr()
                );
                Release_Store_isize(
                    TraceWritingThread_Run_trace_event_unique_atomic485.p(),
                    trace_event_unique_category_group_enabled485 as usize as isize,
                );
            }
            let mut trace_event_unique_tracer485 = ScopedTracer::new();
            let _trace_event_unique_tracer485 = rt::guard(&raw mut trace_event_unique_tracer485);
            if (Relaxed_Load_i8(trace_event_unique_category_group_enabled485 as *const i8) as i32
                & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                    | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                != 0
            {
                let h = AddTraceEvent(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled485,
                    c"v8.Test".as_ptr(),
                    std::ptr::null::<i8>(),
                    kNoId,
                    kNoId,
                    0,
                );
                ScopedTracer::Initialize(
                    &raw mut trace_event_unique_tracer485,
                    trace_event_unique_category_group_enabled485,
                    c"v8.Test".as_ptr(),
                    h,
                );
            }
            TracingController::AddTraceEvent(
                (*this).tracing_controller_,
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
                std::ptr::null_mut::<unique_ptr_ConvertableToTraceFormat>(),
                0,
            );
            TracingController::AddTraceEventWithTimestamp(
                (*this).tracing_controller_,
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
                std::ptr::null_mut::<unique_ptr_ConvertableToTraceFormat>(),
                0,
                0,
            );
        }
    }
}

pub static TraceWritingThread_Run_trace_event_unique_atomic485: rt::Global<isize> = rt::Global::new(0);

impl TraceWritingThread {
    #[inline]
    pub unsafe fn Stop(this: *mut Self) {
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).stopped_.base, true, memory_order_seq_cst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_AddTraceEventMultiThreaded_Test {
    pub base: PlatformTracingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformTracingTest_AddTraceEventMultiThreaded_Test_vtable {
    pub destroy: unsafe fn(*mut PlatformTracingTest_AddTraceEventMultiThreaded_Test),
    pub delete: unsafe fn(*mut PlatformTracingTest_AddTraceEventMultiThreaded_Test),
    pub SetUp: unsafe fn(*mut PlatformTracingTest_AddTraceEventMultiThreaded_Test),
    pub TearDown: unsafe fn(*mut PlatformTracingTest_AddTraceEventMultiThreaded_Test),
    pub TestBody: unsafe fn(*mut PlatformTracingTest_AddTraceEventMultiThreaded_Test),
    pub Setup:
        unsafe fn(*mut PlatformTracingTest_AddTraceEventMultiThreaded_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PlatformTracingTest_AddTraceEventMultiThreaded_Test_VTABLE: rt::Const<(
    rt::VTable<PlatformTracingTest_AddTraceEventMultiThreaded_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PlatformTracingTest_AddTraceEventMultiThreaded_Test_vtable {
        destroy: PlatformTracingTest_AddTraceEventMultiThreaded_Test::dtor,
        delete: |p0| unsafe {
            PlatformTracingTest_AddTraceEventMultiThreaded_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PlatformTracingTest_AddTraceEventMultiThreaded_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PlatformTracingTest_AddTraceEventMultiThreaded_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        PlatformTracingTest::ctor(this as *mut PlatformTracingTest);
        *(this as *mut *const rt::Table) =
            &raw const PlatformTracingTest_AddTraceEventMultiThreaded_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let old_platform = V8::GetCurrentPlatform();
        let mut default_platform = NewDefaultPlatform(
            0,
            idle_task_support::kDisabled,
            in_process_stack_dumping::kDisabled,
            __Cr_unique_ptr_TracingController_f7ec3::new_157(),
            priority_mode::kDontApply,
        );
        let _default_platform = rt::guard(&raw mut default_platform);
        V8::SetPlatformForTesting(default_platform.get());
        let mut tracing = make_unique_TracingController_0();
        let _tracing = rt::guard(&raw mut tracing);
        let tracing_controller = tracing.get();
        DefaultPlatform::SetTracingController(
            default_platform.get() as *mut DefaultPlatform,
            __Cr_unique_ptr_TracingController_f7ec3::__Cr_new_T_192_5224d::<TracingController>(&raw mut tracing),
        );
        let writer =
            rt::new_at(rt::operator_new(size_of::<MockTraceWriter>()) as *mut MockTraceWriter, MockTraceWriter::new());
        let ring_buffer = TraceBuffer::CreateTraceBufferRingBuffer(1, writer as *mut TraceWriter);
        TracingController::Initialize(tracing_controller, ring_buffer);
        let trace_config =
            rt::new_at(rt::operator_new(size_of::<TraceConfig>()) as *mut TraceConfig, TraceConfig::new());
        TraceConfig::AddIncludedCategory(trace_config, c"v8".as_ptr());
        TracingController::StartTracing(tracing_controller, trace_config);
        rt::local!(thread, TraceWritingThread);
        TraceWritingThread::ctor(thread, tracing_controller);
        let _thread = rt::guard(thread);
        Thread::StartSynchronously(thread as *mut Thread);
        let mut trace_event_unique_category_group_enabled522 = Acquire_Load_isize(
            PlatformTracingTest_AddTraceEventMultiThreaded_Test_TestBody_trace_event_unique_atomic522.p(),
        ) as usize as *const u8;
        if trace_event_unique_category_group_enabled522.is_null() {
            let this_3 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled522 = ((**(this_3 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_3, c"v8".as_ptr()
            );
            Release_Store_isize(
                PlatformTracingTest_AddTraceEventMultiThreaded_Test_TestBody_trace_event_unique_atomic522.p(),
                trace_event_unique_category_group_enabled522 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer522 = ScopedTracer::new();
        let _trace_event_unique_tracer522 = rt::guard(&raw mut trace_event_unique_tracer522);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled522 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled522,
                c"v8.Test2".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer522,
                trace_event_unique_category_group_enabled522,
                c"v8.Test2".as_ptr(),
                h,
            );
        }
        let mut trace_event_unique_category_group_enabled523 = Acquire_Load_isize(
            PlatformTracingTest_AddTraceEventMultiThreaded_Test_TestBody_trace_event_unique_atomic523.p(),
        ) as usize as *const u8;
        if trace_event_unique_category_group_enabled523.is_null() {
            let this_4 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled523 = ((**(this_4 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_4, c"v8".as_ptr()
            );
            Release_Store_isize(
                PlatformTracingTest_AddTraceEventMultiThreaded_Test_TestBody_trace_event_unique_atomic523.p(),
                trace_event_unique_category_group_enabled523 as usize as isize,
            );
        }
        let mut trace_event_unique_tracer523 = ScopedTracer::new();
        let _trace_event_unique_tracer523 = rt::guard(&raw mut trace_event_unique_tracer523);
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled523 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            let h = AddTraceEvent(
                b'X' as i8,
                trace_event_unique_category_group_enabled523,
                c"v8.Test2".as_ptr(),
                std::ptr::null::<i8>(),
                kNoId,
                kNoId,
                0,
            );
            ScopedTracer::Initialize(
                &raw mut trace_event_unique_tracer523,
                trace_event_unique_category_group_enabled523,
                c"v8.Test2".as_ptr(),
                h,
            );
        }
        OS::Sleep(TimeDelta::FromMilliseconds(10));
        TracingController::StopTracing(tracing_controller);
        TraceWritingThread::Stop(thread);
        Thread::Join(thread as *mut Thread);
        V8::SetPlatformForTesting(old_platform);
    }
}

pub static PlatformTracingTest_AddTraceEventMultiThreaded_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PlatformTracingTest_AddTraceEventMultiThreaded_Test_test_info_() {
    *PlatformTracingTest_AddTraceEventMultiThreaded_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f5b0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PlatformTracingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddTraceEventMultiThreaded".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_PlatformTracingTest(),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                501,
            ),
            SuiteApiResolver::<PlatformTracingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/libplatform/tracing-unittest.cc".as_ptr(),
                501,
            ),
            unique_ptr_f5b0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PlatformTracingTest_AddTraceEventMultiThreaded_Test>>(
                    TestFactoryImpl::<PlatformTracingTest_AddTraceEventMultiThreaded_Test>::internal_new_bc65a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PlatformTracingTest_AddTraceEventMultiThreaded_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PlatformTracingTest::dtor(this as *mut PlatformTracingTest); }
}

pub static PlatformTracingTest_AddTraceEventMultiThreaded_Test_TestBody_trace_event_unique_atomic522: rt::Global<
    isize,
> = rt::Global::new(0);

pub static PlatformTracingTest_AddTraceEventMultiThreaded_Test_TestBody_trace_event_unique_atomic523: rt::Global<
    isize,
> = rt::Global::new(0);
