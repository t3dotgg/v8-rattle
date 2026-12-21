// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/sys-info-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrSysInfoTestAmountOfPhysicalMemoryTest, UniquePtrSysInfoTestAmountOfVirtualMemoryTest,
    UniquePtrSysInfoTestNumberOfProcessorsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::sys_info::SysInfo;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_le_i32_isize, cmp_helper_lt_isize_i32,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_lt_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SysInfoTestNumberOfProcessorsTest {
    pub base: Test,
}

rt::derives!(SysInfoTestNumberOfProcessorsTest, base: Test);

impl SysInfoTestNumberOfProcessorsTest {
    pub unsafe fn test_body(&self) {
        expect_lt_3!(
            Ptr::to(&mut 0),
            Ptr::to(&mut SysInfo::number_of_processors()),
            c"0",
            c"SysInfo::NumberOfProcessors()",
            c"../../test/unittests/base/sys-info-unittest.cc",
            12
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SysInfoTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NumberOfProcessors".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/sys-info-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    11,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".p(),
                11,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/sys-info-unittest.cc".p(),
                11,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSysInfoTestNumberOfProcessorsTest>(
                    TestFactoryImpl::<SysInfoTestNumberOfProcessorsTest>::new_sys_info_test_number_of_processors_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SysInfoTestNumberOfProcessorsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SYS_INFO_TEST_NUMBER_OF_PROCESSORS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SysInfoTestNumberOfProcessorsTestVtable {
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
pub struct SysInfoTestAmountOfPhysicalMemoryTest {
    pub base: Test,
}

rt::derives!(SysInfoTestAmountOfPhysicalMemoryTest, base: Test);

impl SysInfoTestAmountOfPhysicalMemoryTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_isize_i32(c"0".p(), c"SysInfo::AmountOfPhysicalMemory()".p(), Ptr::to(&mut 0), Ptr::to(&mut SysInfo::amount_of_physical_memory())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/sys-info-unittest.cc".p(),
                    16,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sys_info_test_amount_of_physical_memory_test_test_info() {
    *SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SysInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"AmountOfPhysicalMemory".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/sys-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 15)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/sys-info-unittest.cc".p(), 15), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/sys-info-unittest.cc".p(), 15), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSysInfoTestAmountOfPhysicalMemoryTest>(TestFactoryImpl::<SysInfoTestAmountOfPhysicalMemoryTest>::new_sys_info_test_amount_of_physical_memory_test())).0).release().cast())
    };
}

impl SysInfoTestAmountOfPhysicalMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SYS_INFO_TEST_AMOUNT_OF_PHYSICAL_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SysInfoTestAmountOfPhysicalMemoryTestVtable {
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
pub struct SysInfoTestAmountOfVirtualMemoryTest {
    pub base: Test,
}

rt::derives!(SysInfoTestAmountOfVirtualMemoryTest, base: Test);

impl SysInfoTestAmountOfVirtualMemoryTest {
    pub unsafe fn test_body(&self) {
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_le_i32_isize(c"0".p(), c"SysInfo::AmountOfVirtualMemory()".p(), Ptr::to(&mut 0), Ptr::to(&mut SysInfo::amount_of_virtual_memory())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/sys-info-unittest.cc".p(),
                    21,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_sys_info_test_amount_of_virtual_memory_test_test_info() {
    *SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SysInfoTest".p(), rt::zeroed!(allocator<i8>))).0), c"AmountOfVirtualMemory".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/sys-info-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 20)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/sys-info-unittest.cc".p(), 20), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/sys-info-unittest.cc".p(), 20), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSysInfoTestAmountOfVirtualMemoryTest>(TestFactoryImpl::<SysInfoTestAmountOfVirtualMemoryTest>::new_sys_info_test_amount_of_virtual_memory_test())).0).release().cast())
    };
}

impl SysInfoTestAmountOfVirtualMemoryTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SYS_INFO_TEST_AMOUNT_OF_VIRTUAL_MEMORY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SysInfoTestAmountOfVirtualMemoryTestVtable {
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
