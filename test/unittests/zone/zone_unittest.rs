// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrZoneTest8ByteAlignmentTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest {
    pub base: TestWithPlatform,
}

rt::derives!(ZoneTest, base: TestWithPlatform);

impl ZoneTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ZONE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTestVtable {
    pub destroy: unsafe fn(*mut ZoneTest),
    pub delete: unsafe fn(*mut ZoneTest),
    pub set_up: unsafe fn(*mut ZoneTest),
    pub tear_down: unsafe fn(*mut ZoneTest),
    pub test_body: unsafe fn(*mut ZoneTest),
    pub setup: unsafe fn(*mut ZoneTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_TEST_VTABLE: rt::Const<(rt::VTable<ZoneTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ZoneTestVtable {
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
pub struct ZoneTest8ByteAlignmentTest {
    pub base: ZoneTest,
}

rt::derives!(ZoneTest8ByteAlignmentTest, base: ZoneTest);

impl ZoneTest8ByteAlignmentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".p()));
        for i in 0..16usize {
            assert_eq_2!(
                Ptr::to(&mut (zone.allocate(i).raw() as usize as isize % 8)),
                Ptr::to(&mut 0),
                isize,
                i32,
                c"reinterpret_cast<intptr_t>(zone.Allocate<ZoneTestTag>(i)) % 8",
                c"0",
                c"../../test/unittests/zone/zone-unittest.cc",
                24
            );
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ZoneTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"8ByteAlignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/zone/zone-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    19,
                ))
                .0,
            ),
            get_type_id_zone_test(),
            SuiteApiResolver::<ZoneTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-unittest.cc".p(),
                19,
            ),
            SuiteApiResolver::<ZoneTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-unittest.cc".p(),
                19,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrZoneTest8ByteAlignmentTest>(
                    TestFactoryImpl::<ZoneTest8ByteAlignmentTest>::new_zone_test_8_byte_alignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ZoneTest8ByteAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ZoneTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(ZONE_TEST8_BYTE_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ZoneTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest8ByteAlignmentTestVtable {
    pub destroy: unsafe fn(*mut ZoneTest8ByteAlignmentTest),
    pub delete: unsafe fn(*mut ZoneTest8ByteAlignmentTest),
    pub set_up: unsafe fn(*mut ZoneTest8ByteAlignmentTest),
    pub tear_down: unsafe fn(*mut ZoneTest8ByteAlignmentTest),
    pub test_body: unsafe fn(*mut ZoneTest8ByteAlignmentTest),
    pub setup: unsafe fn(*mut ZoneTest8ByteAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ZONE_TEST8_BYTE_ALIGNMENT_TEST_VTABLE: rt::Const<(rt::VTable<ZoneTest8ByteAlignmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ZoneTest8ByteAlignmentTestVtable {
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
