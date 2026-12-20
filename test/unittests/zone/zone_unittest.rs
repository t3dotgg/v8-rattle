// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-unittest.cc

use crate::lib::memory::{UniquePtrZoneTest8ByteAlignmentTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_zone_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest {
    pub base: TestWithPlatform,
}

impl ZoneTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(ZONE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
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
    type_info: std::ptr::null(),
    slots: ZoneTestVtable {
        destroy: ZoneTest::destroy,
        delete: |p0| unsafe {
            ZoneTest::destroy(p0);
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
pub struct ZoneTest8ByteAlignmentTest {
    pub base: ZoneTest,
}

impl ZoneTest8ByteAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(zone = Zone::construct(allocator, c"TestBody".as_ptr()));
        for i in 0..16usize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<isize, i32>(
                    &raw mut gtest_ar,
                    c"reinterpret_cast<intptr_t>(zone.Allocate<ZoneTestTag>(i)) % 8".as_ptr(),
                    c"0".as_ptr(),
                    &(Zone::allocate(zone, i) as usize as isize % 8),
                    &0,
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
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                            24,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"ZoneTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"8ByteAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                19,
            ))
            .0,
            get_type_id_zone_test(),
            SuiteApiResolver::<ZoneTest>::get_set_up_case_or_suite(
                c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<ZoneTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrZoneTest8ByteAlignmentTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ZoneTest8ByteAlignmentTest>,
                    UniquePtrZoneTest8ByteAlignmentTest,
                >(
                    TestFactoryImpl::<ZoneTest8ByteAlignmentTest>::new_zone_test_8_byte_alignment_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ZoneTest8ByteAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ZoneTest::construct(this as *mut ZoneTest);
        *(this as *mut *const rt::Table) = rt::table!(ZONE_TEST8_BYTE_ALIGNMENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ZoneTest::destroy(this as *mut ZoneTest); }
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
        type_info: std::ptr::null(),
        slots: ZoneTest8ByteAlignmentTestVtable {
            destroy: ZoneTest8ByteAlignmentTest::destroy,
            delete: |p0| unsafe {
                ZoneTest8ByteAlignmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ZoneTest8ByteAlignmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
