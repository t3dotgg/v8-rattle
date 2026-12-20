// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/sys-info-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_33c1_a33c1, make_unique_T_712, unique_ptr_5ea0, unique_ptr_7813};
use crate::lib::string::basic_string;
use crate::src::base::sys_info::SysInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLE_i32_isize, CmpHelperLT_i32_i32, CmpHelperLT_i32_isize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTest_NumberOfProcessors_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTest_NumberOfProcessors_Test_vtable {
    pub destroy: unsafe fn(*mut SysInfoTest_NumberOfProcessors_Test),
    pub delete: unsafe fn(*mut SysInfoTest_NumberOfProcessors_Test),
    pub SetUp: unsafe fn(*mut SysInfoTest_NumberOfProcessors_Test),
    pub TearDown: unsafe fn(*mut SysInfoTest_NumberOfProcessors_Test),
    pub TestBody: unsafe fn(*mut SysInfoTest_NumberOfProcessors_Test),
    pub Setup: unsafe fn(*mut SysInfoTest_NumberOfProcessors_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SysInfoTest_NumberOfProcessors_Test_VTABLE: rt::Const<(
    rt::VTable<SysInfoTest_NumberOfProcessors_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SysInfoTest_NumberOfProcessors_Test_vtable {
        destroy: SysInfoTest_NumberOfProcessors_Test::dtor,
        delete: |p0| unsafe {
            SysInfoTest_NumberOfProcessors_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SysInfoTest_NumberOfProcessors_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SysInfoTest_NumberOfProcessors_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SysInfoTest_NumberOfProcessors_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SysInfo::NumberOfProcessors()".as_ptr(),
                &0,
                &SysInfo::NumberOfProcessors(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                        12,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SysInfoTest_NumberOfProcessors_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SysInfoTest_NumberOfProcessors_Test_test_info_() {
    *SysInfoTest_NumberOfProcessors_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7813);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SysInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NumberOfProcessors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    11,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                11,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                11,
            ),
            unique_ptr_7813::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SysInfoTest_NumberOfProcessors_Test>>(TestFactoryImpl::<
                        SysInfoTest_NumberOfProcessors_Test,
                    >::internal_new_7b1a4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SysInfoTest_NumberOfProcessors_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTest_AmountOfPhysicalMemory_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTest_AmountOfPhysicalMemory_Test_vtable {
    pub destroy: unsafe fn(*mut SysInfoTest_AmountOfPhysicalMemory_Test),
    pub delete: unsafe fn(*mut SysInfoTest_AmountOfPhysicalMemory_Test),
    pub SetUp: unsafe fn(*mut SysInfoTest_AmountOfPhysicalMemory_Test),
    pub TearDown: unsafe fn(*mut SysInfoTest_AmountOfPhysicalMemory_Test),
    pub TestBody: unsafe fn(*mut SysInfoTest_AmountOfPhysicalMemory_Test),
    pub Setup: unsafe fn(*mut SysInfoTest_AmountOfPhysicalMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SysInfoTest_AmountOfPhysicalMemory_Test_VTABLE: rt::Const<(
    rt::VTable<SysInfoTest_AmountOfPhysicalMemory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SysInfoTest_AmountOfPhysicalMemory_Test_vtable {
        destroy: SysInfoTest_AmountOfPhysicalMemory_Test::dtor,
        delete: |p0| unsafe {
            SysInfoTest_AmountOfPhysicalMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SysInfoTest_AmountOfPhysicalMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SysInfoTest_AmountOfPhysicalMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SysInfoTest_AmountOfPhysicalMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SysInfo::AmountOfPhysicalMemory()".as_ptr(),
                &0,
                &SysInfo::AmountOfPhysicalMemory(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SysInfoTest_AmountOfPhysicalMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SysInfoTest_AmountOfPhysicalMemory_Test_test_info_() {
    *SysInfoTest_AmountOfPhysicalMemory_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5ea0);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SysInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AmountOfPhysicalMemory".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        15,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                    15,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                    15,
                ),
                unique_ptr_5ea0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SysInfoTest_AmountOfPhysicalMemory_Test>>(
                        TestFactoryImpl::<SysInfoTest_AmountOfPhysicalMemory_Test>::internal_new_83e3a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SysInfoTest_AmountOfPhysicalMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTest_AmountOfVirtualMemory_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTest_AmountOfVirtualMemory_Test_vtable {
    pub destroy: unsafe fn(*mut SysInfoTest_AmountOfVirtualMemory_Test),
    pub delete: unsafe fn(*mut SysInfoTest_AmountOfVirtualMemory_Test),
    pub SetUp: unsafe fn(*mut SysInfoTest_AmountOfVirtualMemory_Test),
    pub TearDown: unsafe fn(*mut SysInfoTest_AmountOfVirtualMemory_Test),
    pub TestBody: unsafe fn(*mut SysInfoTest_AmountOfVirtualMemory_Test),
    pub Setup: unsafe fn(*mut SysInfoTest_AmountOfVirtualMemory_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SysInfoTest_AmountOfVirtualMemory_Test_VTABLE: rt::Const<(
    rt::VTable<SysInfoTest_AmountOfVirtualMemory_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SysInfoTest_AmountOfVirtualMemory_Test_vtable {
        destroy: SysInfoTest_AmountOfVirtualMemory_Test::dtor,
        delete: |p0| unsafe {
            SysInfoTest_AmountOfVirtualMemory_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SysInfoTest_AmountOfVirtualMemory_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SysInfoTest_AmountOfVirtualMemory_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SysInfoTest_AmountOfVirtualMemory_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLE_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SysInfo::AmountOfVirtualMemory()".as_ptr(),
                &0,
                &SysInfo::AmountOfVirtualMemory(),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static SysInfoTest_AmountOfVirtualMemory_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SysInfoTest_AmountOfVirtualMemory_Test_test_info_() {
    *SysInfoTest_AmountOfVirtualMemory_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_33c1_a33c1);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SysInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AmountOfVirtualMemory".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        20,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                    20,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                    20,
                ),
                __Cr_unique_ptr_33c1_a33c1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SysInfoTest_AmountOfVirtualMemory_Test>>(
                        TestFactoryImpl::<SysInfoTest_AmountOfVirtualMemory_Test>::internal_new_5d502(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SysInfoTest_AmountOfVirtualMemory_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
