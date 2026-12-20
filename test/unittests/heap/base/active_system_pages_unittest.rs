// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/active-system-pages-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_1bff, unique_ptr_6142, unique_ptr_a74f, unique_ptr_cb44, unique_ptr_e186,
    unique_ptr_ffc2,
};
use crate::lib::string::basic_string;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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
pub struct ActiveSystemPagesTest_Add_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_Add_Test_vtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTest_Add_Test),
    pub delete: unsafe fn(*mut ActiveSystemPagesTest_Add_Test),
    pub SetUp: unsafe fn(*mut ActiveSystemPagesTest_Add_Test),
    pub TearDown: unsafe fn(*mut ActiveSystemPagesTest_Add_Test),
    pub TestBody: unsafe fn(*mut ActiveSystemPagesTest_Add_Test),
    pub Setup: unsafe fn(*mut ActiveSystemPagesTest_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ActiveSystemPagesTest_Add_Test_VTABLE: rt::Const<(rt::VTable<ActiveSystemPagesTest_Add_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActiveSystemPagesTest_Add_Test_vtable {
            destroy: ActiveSystemPagesTest_Add_Test::dtor,
            delete: |p0| unsafe {
                ActiveSystemPagesTest_Add_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ActiveSystemPagesTest_Add_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ActiveSystemPagesTest_Add_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ActiveSystemPagesTest_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let kPageSizeBits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, 1, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, 1, kPageSizeBits),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        15,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(1, 2, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 1, 2, kPageSizeBits),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(63, 64, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 63, 64, kPageSizeBits),
                &1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{3}".as_ptr(),
                &ActiveSystemPages::Size(&raw const pages, kPageSizeBits),
                &3,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Try to add page a second time.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, 2, kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, 2, kPageSizeBits),
                &0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static ActiveSystemPagesTest_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ActiveSystemPagesTest_Add_Test_test_info_() {
    *ActiveSystemPagesTest_Add_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cb44);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    12,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                12,
            ),
            unique_ptr_cb44::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ActiveSystemPagesTest_Add_Test>>(TestFactoryImpl::<
                    ActiveSystemPagesTest_Add_Test,
                >::internal_new_22aab(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTest_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_AddUnalignedRange_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_AddUnalignedRange_Test_vtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTest_AddUnalignedRange_Test),
    pub delete: unsafe fn(*mut ActiveSystemPagesTest_AddUnalignedRange_Test),
    pub SetUp: unsafe fn(*mut ActiveSystemPagesTest_AddUnalignedRange_Test),
    pub TearDown: unsafe fn(*mut ActiveSystemPagesTest_AddUnalignedRange_Test),
    pub TestBody: unsafe fn(*mut ActiveSystemPagesTest_AddUnalignedRange_Test),
    pub Setup: unsafe fn(*mut ActiveSystemPagesTest_AddUnalignedRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ActiveSystemPagesTest_AddUnalignedRange_Test_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTest_AddUnalignedRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTest_AddUnalignedRange_Test_vtable {
        destroy: ActiveSystemPagesTest_AddUnalignedRange_Test::dtor,
        delete: |p0| unsafe {
            ActiveSystemPagesTest_AddUnalignedRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ActiveSystemPagesTest_AddUnalignedRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ActiveSystemPagesTest_AddUnalignedRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const ActiveSystemPagesTest_AddUnalignedRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let kPageSizeBits: usize = 12;
        let kPageSize: usize = 1usize.wrapping_shl(kPageSizeBits as u32);
        let kWordSize: usize = 8;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, kPageSize + kWordSize, kPageSizeBits)".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, kPageSize.wrapping_add(kWordSize), kPageSizeBits),
                &2,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(3 * kPageSize - kWordSize, 3 * kPageSize, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::Add(
                    &raw mut pages,
                    3usize.wrapping_mul(kPageSize).wrapping_sub(kWordSize),
                    3usize.wrapping_mul(kPageSize),
                    kPageSizeBits,
                ),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(kPageSize + kWordSize, 3 * kPageSize - kWordSize, kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::Add(
                    &raw mut pages,
                    kPageSize.wrapping_add(kWordSize),
                    3usize.wrapping_mul(kPageSize).wrapping_sub(kWordSize),
                    kPageSizeBits,
                ),
                &0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{3} * kPageSize".as_ptr(),
                &ActiveSystemPages::Size(&raw const pages, kPageSizeBits),
                &3usize.wrapping_mul(kPageSize),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static ActiveSystemPagesTest_AddUnalignedRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ActiveSystemPagesTest_AddUnalignedRange_Test_test_info_() {
    *ActiveSystemPagesTest_AddUnalignedRange_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a74f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddUnalignedRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                24,
            ),
            unique_ptr_a74f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ActiveSystemPagesTest_AddUnalignedRange_Test>>(
                    TestFactoryImpl::<ActiveSystemPagesTest_AddUnalignedRange_Test>::internal_new_b7aa3(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTest_AddUnalignedRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_AddFullBitset_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_AddFullBitset_Test_vtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTest_AddFullBitset_Test),
    pub delete: unsafe fn(*mut ActiveSystemPagesTest_AddFullBitset_Test),
    pub SetUp: unsafe fn(*mut ActiveSystemPagesTest_AddFullBitset_Test),
    pub TearDown: unsafe fn(*mut ActiveSystemPagesTest_AddFullBitset_Test),
    pub TestBody: unsafe fn(*mut ActiveSystemPagesTest_AddFullBitset_Test),
    pub Setup: unsafe fn(*mut ActiveSystemPagesTest_AddFullBitset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ActiveSystemPagesTest_AddFullBitset_Test_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTest_AddFullBitset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTest_AddFullBitset_Test_vtable {
        destroy: ActiveSystemPagesTest_AddFullBitset_Test::dtor,
        delete: |p0| unsafe {
            ActiveSystemPagesTest_AddFullBitset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ActiveSystemPagesTest_AddFullBitset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ActiveSystemPagesTest_AddFullBitset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ActiveSystemPagesTest_AddFullBitset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let kPageSizeBits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, 64, kPageSizeBits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, 64, kPageSizeBits),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::Size(&raw const pages, kPageSizeBits),
                &64,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ActiveSystemPagesTest_AddFullBitset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ActiveSystemPagesTest_AddFullBitset_Test_test_info_() {
    *ActiveSystemPagesTest_AddFullBitset_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ffc2);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AddFullBitset".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        38,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                    38,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                    38,
                ),
                unique_ptr_ffc2::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ActiveSystemPagesTest_AddFullBitset_Test>>(
                        TestFactoryImpl::<ActiveSystemPagesTest_AddFullBitset_Test>::internal_new_a360c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ActiveSystemPagesTest_AddFullBitset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_Reduce_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_Reduce_Test_vtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTest_Reduce_Test),
    pub delete: unsafe fn(*mut ActiveSystemPagesTest_Reduce_Test),
    pub SetUp: unsafe fn(*mut ActiveSystemPagesTest_Reduce_Test),
    pub TearDown: unsafe fn(*mut ActiveSystemPagesTest_Reduce_Test),
    pub TestBody: unsafe fn(*mut ActiveSystemPagesTest_Reduce_Test),
    pub Setup: unsafe fn(*mut ActiveSystemPagesTest_Reduce_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ActiveSystemPagesTest_Reduce_Test_VTABLE: rt::Const<
    (rt::VTable<ActiveSystemPagesTest_Reduce_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTest_Reduce_Test_vtable {
        destroy: ActiveSystemPagesTest_Reduce_Test::dtor,
        delete: |p0| unsafe {
            ActiveSystemPagesTest_Reduce_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ActiveSystemPagesTest_Reduce_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ActiveSystemPagesTest_Reduce_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ActiveSystemPagesTest_Reduce_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut original = ActiveSystemPages::new();
        let kPageSizeBits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original.Add(0, 3, kPageSizeBits)".as_ptr(),
                c"size_t{3}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut original, 0, 3, kPageSizeBits),
                &3,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut updated = ActiveSystemPages::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"updated.Add(1, 3, kPageSizeBits)".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut updated, 1, 3, kPageSizeBits),
                &2,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original.Reduce(updated)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::Reduce(&raw mut original, updated),
                &1,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ActiveSystemPagesTest_Reduce_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ActiveSystemPagesTest_Reduce_Test_test_info_() {
    *ActiveSystemPagesTest_Reduce_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6142);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Reduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                46,
            ),
            unique_ptr_6142::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ActiveSystemPagesTest_Reduce_Test>>(TestFactoryImpl::<
                    ActiveSystemPagesTest_Reduce_Test,
                >::internal_new_d5ccc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTest_Reduce_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_ReduceFullBitset_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_ReduceFullBitset_Test_vtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTest_ReduceFullBitset_Test),
    pub delete: unsafe fn(*mut ActiveSystemPagesTest_ReduceFullBitset_Test),
    pub SetUp: unsafe fn(*mut ActiveSystemPagesTest_ReduceFullBitset_Test),
    pub TearDown: unsafe fn(*mut ActiveSystemPagesTest_ReduceFullBitset_Test),
    pub TestBody: unsafe fn(*mut ActiveSystemPagesTest_ReduceFullBitset_Test),
    pub Setup: unsafe fn(*mut ActiveSystemPagesTest_ReduceFullBitset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ActiveSystemPagesTest_ReduceFullBitset_Test_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTest_ReduceFullBitset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTest_ReduceFullBitset_Test_vtable {
        destroy: ActiveSystemPagesTest_ReduceFullBitset_Test::dtor,
        delete: |p0| unsafe {
            ActiveSystemPagesTest_ReduceFullBitset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: ActiveSystemPagesTest_ReduceFullBitset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ActiveSystemPagesTest_ReduceFullBitset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ActiveSystemPagesTest_ReduceFullBitset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut original = ActiveSystemPages::new();
        let kPageSizeBits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut original, 0, 64, kPageSizeBits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut updated = ActiveSystemPages::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"updated.Add(63, 64, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut updated, 63, 64, kPageSizeBits),
                &1,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"original.Reduce(updated)".as_ptr(),
                c"size_t{63}".as_ptr(),
                &ActiveSystemPages::Reduce(&raw mut original, updated),
                &63,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static ActiveSystemPagesTest_ReduceFullBitset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ActiveSystemPagesTest_ReduceFullBitset_Test_test_info_() {
    *ActiveSystemPagesTest_ReduceFullBitset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1bff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReduceFullBitset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    57,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                57,
            ),
            unique_ptr_1bff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ActiveSystemPagesTest_ReduceFullBitset_Test>>(
                    TestFactoryImpl::<ActiveSystemPagesTest_ReduceFullBitset_Test>::internal_new_a30fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTest_ReduceFullBitset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_Clear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTest_Clear_Test),
    pub delete: unsafe fn(*mut ActiveSystemPagesTest_Clear_Test),
    pub SetUp: unsafe fn(*mut ActiveSystemPagesTest_Clear_Test),
    pub TearDown: unsafe fn(*mut ActiveSystemPagesTest_Clear_Test),
    pub TestBody: unsafe fn(*mut ActiveSystemPagesTest_Clear_Test),
    pub Setup: unsafe fn(*mut ActiveSystemPagesTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ActiveSystemPagesTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<ActiveSystemPagesTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActiveSystemPagesTest_Clear_Test_vtable {
            destroy: ActiveSystemPagesTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                ActiveSystemPagesTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ActiveSystemPagesTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ActiveSystemPagesTest_Clear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ActiveSystemPagesTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let kPageSizeBits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, 64, kPageSizeBits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Clear()".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::Clear(&raw mut pages),
                &64,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::Size(&raw const pages, kPageSizeBits),
                &0,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Add(0, 2, kPageSizeBits)".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::Add(&raw mut pages, 0, 2, kPageSizeBits),
                &2,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Clear()".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::Clear(&raw mut pages),
                &2,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::Size(&raw const pages, kPageSizeBits),
                &0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static ActiveSystemPagesTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ActiveSystemPagesTest_Clear_Test_test_info_() {
    *ActiveSystemPagesTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e186);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                68,
            ),
            unique_ptr_e186::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ActiveSystemPagesTest_Clear_Test>>(TestFactoryImpl::<
                    ActiveSystemPagesTest_Clear_Test,
                >::internal_new_e0f60(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
