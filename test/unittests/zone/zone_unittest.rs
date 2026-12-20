// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/zone/zone-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_6b50_96b50, make_unique_T_712};
use crate::lib::string::basic_string;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ZoneTest;
use crate::test_::unittests::test_utils::WithDefaultPlatformMixin;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest {
    pub base: WithDefaultPlatformMixin<Test>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest_vtable {
    pub destroy: unsafe fn(*mut ZoneTest),
    pub delete: unsafe fn(*mut ZoneTest),
    pub SetUp: unsafe fn(*mut ZoneTest),
    pub TearDown: unsafe fn(*mut ZoneTest),
    pub TestBody: unsafe fn(*mut ZoneTest),
    pub Setup: unsafe fn(*mut ZoneTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneTest_VTABLE: rt::Const<(rt::VTable<ZoneTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ZoneTest_vtable {
        destroy: ZoneTest::dtor,
        delete: |p0| unsafe {
            ZoneTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ZoneTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const ZoneTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest_8ByteAlignment_Test {
    pub base: ZoneTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneTest_8ByteAlignment_Test_vtable {
    pub destroy: unsafe fn(*mut ZoneTest_8ByteAlignment_Test),
    pub delete: unsafe fn(*mut ZoneTest_8ByteAlignment_Test),
    pub SetUp: unsafe fn(*mut ZoneTest_8ByteAlignment_Test),
    pub TearDown: unsafe fn(*mut ZoneTest_8ByteAlignment_Test),
    pub TestBody: unsafe fn(*mut ZoneTest_8ByteAlignment_Test),
    pub Setup: unsafe fn(*mut ZoneTest_8ByteAlignment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ZoneTest_8ByteAlignment_Test_VTABLE: rt::Const<(rt::VTable<ZoneTest_8ByteAlignment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ZoneTest_8ByteAlignment_Test_vtable {
            destroy: ZoneTest_8ByteAlignment_Test::dtor,
            delete: |p0| unsafe {
                ZoneTest_8ByteAlignment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ZoneTest_8ByteAlignment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ZoneTest_8ByteAlignment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(allocator, AccountingAllocator);
        AccountingAllocator::ctor(allocator);
        let _allocator = rt::guard(allocator);
        rt::local!(zone, Zone);
        Zone::ctor(zone, allocator, c"TestBody".as_ptr());
        let _zone = rt::guard(zone);
        for i in 0..16usize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_isize_i32(
                    &raw mut gtest_ar,
                    c"reinterpret_cast<intptr_t>(zone.Allocate<ZoneTestTag>(i)) % 8".as_ptr(),
                    c"0".as_ptr(),
                    &(Zone::Allocate(zone, i) as usize as isize % 8),
                    &0,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                            24,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ZoneTest::ctor(this as *mut ZoneTest);
        *(this as *mut *const rt::Table) = &raw const ZoneTest_8ByteAlignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ZoneTest_8ByteAlignment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ZoneTest_8ByteAlignment_Test_test_info_() {
    *ZoneTest_8ByteAlignment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6b50_96b50);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ZoneTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"8ByteAlignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_ZoneTest(),
            SuiteApiResolver::<ZoneTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<ZoneTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/zone/zone-unittest.cc".as_ptr(),
                19,
            ),
            __Cr_unique_ptr_6b50_96b50::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ZoneTest_8ByteAlignment_Test>>(TestFactoryImpl::<
                    ZoneTest_8ByteAlignment_Test,
                >::internal_new_0a438(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ZoneTest_8ByteAlignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneTest::dtor(this as *mut ZoneTest); }
}
