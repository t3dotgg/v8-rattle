// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/sys-info-unittest.cc

use crate::lib::memory::{
    UniquePtrSysInfoTestAmountOfPhysicalMemoryTest, UniquePtrSysInfoTestAmountOfVirtualMemoryTest,
    UniquePtrSysInfoTestNumberOfProcessorsTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::sys_info::SysInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_i32_isize, cmp_helper_lt_i32, cmp_helper_lt_isize_i32,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestNumberOfProcessorsTest {
    pub base: Test,
}

impl SysInfoTestNumberOfProcessorsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SysInfo::NumberOfProcessors()".as_ptr(),
                &0,
                &SysInfo::number_of_processors(),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                        12,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSysInfoTestNumberOfProcessorsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SysInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NumberOfProcessors".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                11,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                11,
            ),
            UniquePtrSysInfoTestNumberOfProcessorsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SysInfoTestNumberOfProcessorsTest>>(TestFactoryImplVtable::<SysInfoTestNumberOfProcessorsTest>::new_sys_info_test_number_of_processors_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SysInfoTestNumberOfProcessorsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SYS_INFO_TEST_NUMBER_OF_PROCESSORS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestNumberOfProcessorsTestVtable {
    pub destroy: unsafe fn(*mut SysInfoTestNumberOfProcessorsTest),
    pub delete: unsafe fn(*mut SysInfoTestNumberOfProcessorsTest),
    pub set_up: unsafe fn(*mut SysInfoTestNumberOfProcessorsTest),
    pub tear_down: unsafe fn(*mut SysInfoTestNumberOfProcessorsTest),
    pub test_body: unsafe fn(*mut SysInfoTestNumberOfProcessorsTest),
    pub setup: unsafe fn(*mut SysInfoTestNumberOfProcessorsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SYS_INFO_TEST_NUMBER_OF_PROCESSORS_TEST_VTABLE: rt::Const<(
    rt::VTable<SysInfoTestNumberOfProcessorsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SysInfoTestNumberOfProcessorsTestVtable {
        destroy: SysInfoTestNumberOfProcessorsTest::destroy,
        delete: |p0| unsafe {
            SysInfoTestNumberOfProcessorsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SysInfoTestNumberOfProcessorsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestAmountOfPhysicalMemoryTest {
    pub base: Test,
}

impl SysInfoTestAmountOfPhysicalMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_isize_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SysInfo::AmountOfPhysicalMemory()".as_ptr(),
                &0,
                &SysInfo::amount_of_physical_memory(),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sys_info_test_amount_of_physical_memory_test_test_info() {
    *SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSysInfoTestAmountOfPhysicalMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SysInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AmountOfPhysicalMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                15,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                15,
            ),
            UniquePtrSysInfoTestAmountOfPhysicalMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SysInfoTestAmountOfPhysicalMemoryTest>>(TestFactoryImplVtable::<SysInfoTestAmountOfPhysicalMemoryTest>::new_sys_info_test_amount_of_physical_memory_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SysInfoTestAmountOfPhysicalMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestAmountOfPhysicalMemoryTestVtable {
    pub destroy: unsafe fn(*mut SysInfoTestAmountOfPhysicalMemoryTest),
    pub delete: unsafe fn(*mut SysInfoTestAmountOfPhysicalMemoryTest),
    pub set_up: unsafe fn(*mut SysInfoTestAmountOfPhysicalMemoryTest),
    pub tear_down: unsafe fn(*mut SysInfoTestAmountOfPhysicalMemoryTest),
    pub test_body: unsafe fn(*mut SysInfoTestAmountOfPhysicalMemoryTest),
    pub setup: unsafe fn(*mut SysInfoTestAmountOfPhysicalMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<SysInfoTestAmountOfPhysicalMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SysInfoTestAmountOfPhysicalMemoryTestVtable {
        destroy: SysInfoTestAmountOfPhysicalMemoryTest::destroy,
        delete: |p0| unsafe {
            SysInfoTestAmountOfPhysicalMemoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SysInfoTestAmountOfPhysicalMemoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestAmountOfVirtualMemoryTest {
    pub base: Test,
}

impl SysInfoTestAmountOfVirtualMemoryTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SysInfo::AmountOfVirtualMemory()".as_ptr(),
                &0,
                &SysInfo::amount_of_virtual_memory(),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_sys_info_test_amount_of_virtual_memory_test_test_info() {
    *SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSysInfoTestAmountOfVirtualMemoryTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SysInfoTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AmountOfVirtualMemory".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".as_ptr(),
                20,
            ),
            UniquePtrSysInfoTestAmountOfVirtualMemoryTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SysInfoTestAmountOfVirtualMemoryTest>>(TestFactoryImplVtable::<SysInfoTestAmountOfVirtualMemoryTest>::new_sys_info_test_amount_of_virtual_memory_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SysInfoTestAmountOfVirtualMemoryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestAmountOfVirtualMemoryTestVtable {
    pub destroy: unsafe fn(*mut SysInfoTestAmountOfVirtualMemoryTest),
    pub delete: unsafe fn(*mut SysInfoTestAmountOfVirtualMemoryTest),
    pub set_up: unsafe fn(*mut SysInfoTestAmountOfVirtualMemoryTest),
    pub tear_down: unsafe fn(*mut SysInfoTestAmountOfVirtualMemoryTest),
    pub test_body: unsafe fn(*mut SysInfoTestAmountOfVirtualMemoryTest),
    pub setup: unsafe fn(*mut SysInfoTestAmountOfVirtualMemoryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_VTABLE: rt::Const<(
    rt::VTable<SysInfoTestAmountOfVirtualMemoryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SysInfoTestAmountOfVirtualMemoryTestVtable {
        destroy: SysInfoTestAmountOfVirtualMemoryTest::destroy,
        delete: |p0| unsafe {
            SysInfoTestAmountOfVirtualMemoryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SysInfoTestAmountOfVirtualMemoryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
