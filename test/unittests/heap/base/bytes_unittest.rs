// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/bytes-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytesAndDurationTestClearTest, UniquePtrBytesAndDurationTestEmptyTest,
    UniquePtrBytesAndDurationTestInitialAsAverageTest, UniquePtrBytesAndDurationTestMakeBytesAndDurationTest,
    UniquePtrBytesAndDurationTestMaxSpeedTest, UniquePtrBytesAndDurationTestMinSpeedTest,
    UniquePtrBytesAndDurationTestRingBufferAverageTest, UniquePtrBytesAndDurationTestSelectedDurationTest,
    UniquePtrSmoothedBytesAndDurationUpdateTest, UniquePtrSmoothedBytesAndDurationZeroDeltaTest, allocator,
    make_unique,
};
use crate::lib::optional::{NULLOPT, NULLOPT_STATIC, nullopt_t, optional_2, optional_3};
use crate::lib::string::string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::ring_buffer::{BytesAndDurationBuffer, RING_BUFFER_SIZE};
use crate::src::heap::base::bytes::{BytesAndDuration, SmoothedBytesAndDuration, average_speed};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_double_eq, expect_double_eq_2, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMakeBytesAndDurationTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestMakeBytesAndDurationTest, base: Test);

impl BytesAndDurationTestMakeBytesAndDurationTest {
    pub unsafe fn test_body(&self) {
        let bad = BytesAndDuration::with_bytes(17, TimeDelta::from_milliseconds(35));
        expect_eq!(
            bad.bytes.p(),
            Ptr::to(&mut 17),
            usize,
            u32,
            c"bad.bytes",
            c"17u",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            16
        );
        expect_eq_2!(
            Ptr::to(&mut bad.duration.in_milliseconds()),
            Ptr::to(&mut 35),
            isize,
            i32,
            c"bad.duration.InMilliseconds()",
            c"35",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            17
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0), c"MakeBytesAndDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 13)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 13), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 13), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestMakeBytesAndDurationTest>(TestFactoryImpl::<BytesAndDurationTestMakeBytesAndDurationTest>::new_bytes_and_duration_test_make_bytes_and_duration_test())).0).release().cast())
    };
}

impl BytesAndDurationTestMakeBytesAndDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMakeBytesAndDurationTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestMakeBytesAndDurationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_MAKE_BYTES_AND_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestMakeBytesAndDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytesAndDurationTestMakeBytesAndDurationTestVtable {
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
pub struct BytesAndDurationTestInitialAsAverageTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestInitialAsAverageTest, base: Test);

impl BytesAndDurationTestInitialAsAverageTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        expect_double_eq_2!(
            100.0 / 2.0,
            *(*Ptr::to(&mut average_speed(
                buffer,
                BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(2)),
                optional_3::from_nullopt_t(NULLOPT),
                0,
                usize::MAX
            )))
            .deref_move(),
            c"100.0 / 2",
            c"*AverageSpeed( buffer, BytesAndDuration(100, v8::base::TimeDelta::FromMilliseconds(2)), std::nullopt)",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            27
        );
    }
}

pub static BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_initial_as_average_test_test_info() {
    *BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0), c"InitialAsAverage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 20), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestInitialAsAverageTest>(TestFactoryImpl::<BytesAndDurationTestInitialAsAverageTest>::new_bytes_and_duration_test_initial_as_average_test())).0).release().cast())
    };
}

impl BytesAndDurationTestInitialAsAverageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestInitialAsAverageTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestInitialAsAverageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_INITIAL_AS_AVERAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestInitialAsAverageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytesAndDurationTestInitialAsAverageTestVtable {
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
pub struct BytesAndDurationTestSelectedDurationTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestSelectedDurationTest, base: Test);

impl BytesAndDurationTestSelectedDurationTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        // The entry will be ignored because of the selected duration below filtering
        // for the last 2ms.
        buffer.push(Ptr::to(&mut BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(8))));
        expect_double_eq_2!(100.0 / 2.0, *(*Ptr::to(&mut average_speed(buffer, BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(2)), optional_3::from_value(TimeDelta::from_milliseconds(2)), 0, usize::MAX))).deref_move(), c"100.0 / 2", c"*AverageSpeed( buffer, BytesAndDuration(100, v8::base::TimeDelta::FromMilliseconds(2)), v8::base::TimeDelta::FromMilliseconds(2))", c"../../test/unittests/heap/base/bytes-unittest.cc", 40);
    }
}

pub static BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_selected_duration_test_test_info() {
    *BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SelectedDuration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 30)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 30), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 30), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestSelectedDurationTest>(TestFactoryImpl::<BytesAndDurationTestSelectedDurationTest>::new_bytes_and_duration_test_selected_duration_test())).0).release().cast())
    };
}

impl BytesAndDurationTestSelectedDurationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestSelectedDurationTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestSelectedDurationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_SELECTED_DURATION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestSelectedDurationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytesAndDurationTestSelectedDurationTestVtable {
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
pub struct BytesAndDurationTestEmptyTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestEmptyTest, base: Test);

impl BytesAndDurationTestEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        expect_eq_2!(
            NULLOPT_STATIC.p(),
            Ptr::to(&mut average_speed(
                buffer,
                BytesAndDuration::new(),
                optional_3::from_nullopt_t(NULLOPT),
                0,
                usize::MAX
            )),
            nullopt_t,
            optional_2<f64>,
            c"std::nullopt",
            c"AverageSpeed(buffer, BytesAndDuration(), std::nullopt)",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            46
        );
    }
}

pub static BYTES_AND_DURATION_TEST_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_empty_test_test_info() {
    *BYTES_AND_DURATION_TEST_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    43,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                43,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                43,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestEmptyTest>(
                    TestFactoryImpl::<BytesAndDurationTestEmptyTest>::new_bytes_and_duration_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytesAndDurationTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestEmptyTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<BytesAndDurationTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytesAndDurationTestEmptyTestVtable {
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
pub struct BytesAndDurationTestClearTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestClearTest, base: Test);

impl BytesAndDurationTestClearTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        buffer.push(Ptr::to(&mut BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(2))));
        expect_double_eq!(
            100.0 / 2.0,
            *(*Ptr::to(&mut average_speed(
                buffer,
                BytesAndDuration::new(),
                optional_3::from_nullopt_t(NULLOPT),
                0,
                usize::MAX
            )))
            .deref_move(),
            c"100.0 / 2",
            c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            53
        );
        buffer.clear();
        expect_eq_2!(
            NULLOPT_STATIC.p(),
            Ptr::to(&mut average_speed(
                buffer,
                BytesAndDuration::new(),
                optional_3::from_nullopt_t(NULLOPT),
                0,
                usize::MAX
            )),
            nullopt_t,
            optional_2<f64>,
            c"std::nullopt",
            c"AverageSpeed(buffer, BytesAndDuration(), std::nullopt)",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            56
        );
    }
}

pub static BYTES_AND_DURATION_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_clear_test_test_info() {
    *BYTES_AND_DURATION_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    49,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                49,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                49,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestClearTest>(
                    TestFactoryImpl::<BytesAndDurationTestClearTest>::new_bytes_and_duration_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BytesAndDurationTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestClearTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestClearTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<BytesAndDurationTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytesAndDurationTestClearTestVtable {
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
pub struct BytesAndDurationTestMaxSpeedTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestMaxSpeedTest, base: Test);

impl BytesAndDurationTestMaxSpeedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        buffer.push(Ptr::to(&mut BytesAndDuration::with_bytes(MAX_BYTES_PER_MS, TimeDelta::from_milliseconds_d(0.5))));
        let bounded_speed = *(*Ptr::to(&mut average_speed(
            buffer,
            BytesAndDuration::new(),
            optional_3::from_nullopt_t(NULLOPT),
            0,
            MAX_BYTES_PER_MS,
        )))
        .deref_move();
        expect_double_eq_2!(
            MAX_BYTES_PER_MS as f64,
            bounded_speed,
            c"double{kMaxBytesPerMs}",
            c"bounded_speed",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            66
        );
    }
}

pub static BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_max_speed_test_test_info() {
    *BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MaxSpeed".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    59,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                59,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                59,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestMaxSpeedTest>(
                    TestFactoryImpl::<BytesAndDurationTestMaxSpeedTest>::new_bytes_and_duration_test_max_speed_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const MAX_BYTES_PER_MS: usize = 1024;

impl BytesAndDurationTestMaxSpeedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMaxSpeedTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestMaxSpeedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_MAX_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestMaxSpeedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytesAndDurationTestMaxSpeedTestVtable {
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
pub struct BytesAndDurationTestMinSpeedTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestMinSpeedTest, base: Test);

impl BytesAndDurationTestMinSpeedTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        buffer.push(Ptr::to(&mut BytesAndDuration::with_bytes(MIN_BYTES_PER_MS, TimeDelta::from_milliseconds_d(2.0))));
        let bounded_speed = *(*Ptr::to(&mut average_speed(
            buffer,
            BytesAndDuration::new(),
            optional_3::from_nullopt_t(NULLOPT),
            MIN_BYTES_PER_MS,
            usize::MAX,
        )))
        .deref_move();
        expect_double_eq_2!(
            MIN_BYTES_PER_MS as f64,
            bounded_speed,
            c"double{kMinBytesPerMs}",
            c"bounded_speed",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            76
        );
    }
}

pub static BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_min_speed_test_test_info() {
    *BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MinSpeed".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    69,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                69,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                69,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestMinSpeedTest>(
                    TestFactoryImpl::<BytesAndDurationTestMinSpeedTest>::new_bytes_and_duration_test_min_speed_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const MIN_BYTES_PER_MS: usize = 1;

impl BytesAndDurationTestMinSpeedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestMinSpeedTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestMinSpeedTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestMinSpeedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_MIN_SPEED_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestMinSpeedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytesAndDurationTestMinSpeedTestVtable {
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
pub struct BytesAndDurationTestRingBufferAverageTest {
    pub base: Test,
}

rt::derives!(BytesAndDurationTestRingBufferAverageTest, base: Test);

impl BytesAndDurationTestRingBufferAverageTest {
    pub unsafe fn test_body(&self) {
        rt::local!(buffer = BytesAndDurationBuffer::construct());
        let mut sum: usize = 0;
        for i in 0..RING_BUFFER_SIZE as usize {
            sum = sum.wrapping_add(i + 1);
            buffer.push(Ptr::to(&mut BytesAndDuration::with_bytes(i + 1, TimeDelta::from_milliseconds_d(1.0))));
            expect_double_eq_2!(
                sum as f64 / (i + 1) as f64,
                *(*Ptr::to(&mut average_speed(
                    buffer,
                    BytesAndDuration::new(),
                    optional_3::from_nullopt_t(NULLOPT),
                    0,
                    usize::MAX
                )))
                .deref_move(),
                c"static_cast<double>(sum) / (i + 1)",
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)",
                c"../../test/unittests/heap/base/bytes-unittest.cc",
                87
            );
        }
        expect_double_eq!(
            sum as f64 / RING_BUFFER_SIZE as i32 as f64,
            *(*Ptr::to(&mut average_speed(
                buffer,
                BytesAndDuration::new(),
                optional_3::from_nullopt_t(NULLOPT),
                0,
                usize::MAX
            )))
            .deref_move(),
            c"static_cast<double>(sum) / BytesAndDurationBuffer::kSize",
            c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            90
        );
        // Overflow the ring buffer.
        buffer.push(Ptr::to(&mut BytesAndDuration::with_bytes(100, TimeDelta::from_milliseconds(1))));
        expect_double_eq_2!(
            sum.wrapping_add(100).wrapping_sub(1) as f64 / RING_BUFFER_SIZE as i32 as f64,
            *(*Ptr::to(&mut average_speed(
                buffer,
                BytesAndDuration::new(),
                optional_3::from_nullopt_t(NULLOPT),
                0,
                usize::MAX
            )))
            .deref_move(),
            c"static_cast<double>(sum + 100 - 1) / BytesAndDurationBuffer::kSize",
            c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            95
        );
    }
}

pub static BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytes_and_duration_test_ring_buffer_average_test_test_info() {
    *BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytesAndDurationTest".p(), rt::zeroed!(allocator<i8>))).0), c"RingBufferAverage".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 79), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytesAndDurationTestRingBufferAverageTest>(TestFactoryImpl::<BytesAndDurationTestRingBufferAverageTest>::new_bytes_and_duration_test_ring_buffer_average_test())).0).release().cast())
    };
}

impl BytesAndDurationTestRingBufferAverageTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTestRingBufferAverageTestVtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub delete: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub set_up: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub tear_down: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub test_body: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest),
    pub setup: unsafe fn(*mut BytesAndDurationTestRingBufferAverageTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTES_AND_DURATION_TEST_RING_BUFFER_AVERAGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTestRingBufferAverageTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytesAndDurationTestRingBufferAverageTestVtable {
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
pub struct SmoothedBytesAndDurationZeroDeltaTest {
    pub base: Test,
}

rt::derives!(SmoothedBytesAndDurationZeroDeltaTest, base: Test);

impl SmoothedBytesAndDurationZeroDeltaTest {
    pub unsafe fn test_body(&self) {
        let smoothed_throughput = SmoothedBytesAndDuration::new(TimeDelta::from_seconds(1), TimeDelta::from_seconds(1));
        expect_eq!(
            Ptr::to(&mut smoothed_throughput.get_throughput()),
            Ptr::to(&mut 0),
            f64,
            i32,
            c"smoothed_throughput.GetThroughput()",
            c"0",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            102
        );
        // NaN rate is ignored.
        smoothed_throughput.update(BytesAndDuration::with_bytes(10, TimeDelta::new()));
        expect_eq_2!(
            Ptr::to(&mut smoothed_throughput.get_throughput()),
            Ptr::to(&mut 0),
            f64,
            i32,
            c"smoothed_throughput.GetThroughput()",
            c"0",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            106
        );
    }
}

pub static SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_smoothed_bytes_and_duration_zero_delta_test_test_info() {
    *SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmoothedBytesAndDuration".p(), rt::zeroed!(allocator<i8>))).0), c"ZeroDelta".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 98)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 98), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/base/bytes-unittest.cc".p(), 98), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmoothedBytesAndDurationZeroDeltaTest>(TestFactoryImpl::<SmoothedBytesAndDurationZeroDeltaTest>::new_smoothed_bytes_and_duration_zero_delta_test())).0).release().cast())
    };
}

impl SmoothedBytesAndDurationZeroDeltaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDurationZeroDeltaTestVtable {
    pub destroy: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub delete: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub set_up: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub tear_down: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub test_body: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest),
    pub setup: unsafe fn(*mut SmoothedBytesAndDurationZeroDeltaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMOOTHED_BYTES_AND_DURATION_ZERO_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<SmoothedBytesAndDurationZeroDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmoothedBytesAndDurationZeroDeltaTestVtable {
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
pub struct SmoothedBytesAndDurationUpdateTest {
    pub base: Test,
}

rt::derives!(SmoothedBytesAndDurationUpdateTest, base: Test);

impl SmoothedBytesAndDurationUpdateTest {
    pub unsafe fn test_body(&self) {
        let smoothed_throughput =
            SmoothedBytesAndDuration::new(TimeDelta::from_milliseconds(1), TimeDelta::from_milliseconds(1));
        expect_eq!(
            Ptr::to(&mut smoothed_throughput.get_throughput()),
            Ptr::to(&mut 0),
            f64,
            i32,
            c"smoothed_throughput.GetThroughput()",
            c"0",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            114
        );
        // Smoothed update from the original throughput, with 1ms half-life.
        smoothed_throughput.update(BytesAndDuration::with_bytes(10, TimeDelta::from_milliseconds(1)));
        expect_eq!(
            Ptr::to(&mut smoothed_throughput.get_throughput()),
            Ptr::to(&mut 5.0),
            f64,
            f64,
            c"smoothed_throughput.GetThroughput()",
            c"5.0",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            119
        );
        // After long enough, the throughput will converge.
        smoothed_throughput.update(BytesAndDuration::with_bytes(1000, TimeDelta::from_milliseconds(1000)));
        expect_eq!(
            Ptr::to(&mut smoothed_throughput.get_throughput()),
            Ptr::to(&mut 1.0),
            f64,
            f64,
            c"smoothed_throughput.GetThroughput()",
            c"1.0",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            124
        );
        // The throughput decays with a half-life of 1ms.
        expect_eq!(
            Ptr::to(&mut smoothed_throughput.get_throughput_for_testing(TimeDelta::from_milliseconds(1))),
            Ptr::to(&mut 0.5),
            f64,
            f64,
            c"smoothed_throughput.GetThroughputForTesting( v8::base::TimeDelta::FromMilliseconds(1))",
            c"0.5",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            129
        );
        smoothed_throughput.update(BytesAndDuration::with_bytes(0, TimeDelta::from_milliseconds(1)));
        expect_eq_2!(
            Ptr::to(&mut smoothed_throughput.get_throughput()),
            Ptr::to(&mut 0.5),
            f64,
            f64,
            c"smoothed_throughput.GetThroughput()",
            c"0.5",
            c"../../test/unittests/heap/base/bytes-unittest.cc",
            132
        );
    }
}

pub static SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_smoothed_bytes_and_duration_update_test_test_info() {
    *SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmoothedBytesAndDuration".p(), rt::zeroed!(allocator<i8>))).0),
            c"Update".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                109,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/bytes-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmoothedBytesAndDurationUpdateTest>(
                    TestFactoryImpl::<SmoothedBytesAndDurationUpdateTest>::new_smoothed_bytes_and_duration_update_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmoothedBytesAndDurationUpdateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDurationUpdateTestVtable {
    pub destroy: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub delete: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub set_up: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub tear_down: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub test_body: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest),
    pub setup: unsafe fn(*mut SmoothedBytesAndDurationUpdateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMOOTHED_BYTES_AND_DURATION_UPDATE_TEST_VTABLE: rt::Const<(
    rt::VTable<SmoothedBytesAndDurationUpdateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmoothedBytesAndDurationUpdateTestVtable {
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
