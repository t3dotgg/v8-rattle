// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-bitmap-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1aa0_d1aa0, __Cr_unique_ptr_1b8c_ef98399a61f91b8c, __Cr_unique_ptr_6d8a_76d8a, make_unique_T_712,
    unique_ptr_29d3, unique_ptr_2a57, unique_ptr_2ca0, unique_ptr_9648, unique_ptr_99c9, unique_ptr_b828,
    unique_ptr_c1a3, unique_ptr_ccca, unique_ptr_e757, unique_ptr_f2f3, unique_ptr_fedb,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{CmpEQImpl_usize_usize, V8_Fatal};
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::heap::marking::{MarkBit, MarkingBitmap};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithMarkingBitmap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithMarkingBitmap {
    pub base: Test,
    pub bitmap_: MarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithMarkingBitmap_vtable {
    pub destroy: unsafe fn(*mut TestWithMarkingBitmap),
    pub delete: unsafe fn(*mut TestWithMarkingBitmap),
    pub SetUp: unsafe fn(*mut TestWithMarkingBitmap),
    pub TearDown: unsafe fn(*mut TestWithMarkingBitmap),
    pub TestBody: unsafe fn(*mut TestWithMarkingBitmap),
    pub Setup: unsafe fn(*mut TestWithMarkingBitmap) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithMarkingBitmap_VTABLE: rt::Const<(rt::VTable<TestWithMarkingBitmap_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithMarkingBitmap_vtable {
            destroy: TestWithMarkingBitmap::dtor,
            delete: |p0| unsafe {
                TestWithMarkingBitmap::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithMarkingBitmap {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const TestWithMarkingBitmap_VTABLE.0.0.slots as *const rt::Table;
        MarkingBitmap::ctor(&raw mut (*this).bitmap_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    #[inline]
    pub unsafe fn raw_bitmap(this: *mut Self) -> *mut u8 { Self::bitmap(this) as *mut u8 }

    #[inline]
    pub unsafe fn bitmap(this: *mut Self) -> *mut MarkingBitmap { &raw mut (*this).bitmap_ }
}

pub const kMarkedCell: usize = usize::MAX;

pub static kMarkedCell_: rt::Const<usize> = rt::Const::new(kMarkedCell);

pub const kLowerHalfMarkedCell: usize = kMarkedCell >> (size_of::<usize>() * 8 / 2);

pub const kHigherHalfMarkedCell: usize = !kLowerHalfMarkedCell;

pub static kHigherHalfMarkedCell_: rt::Const<usize> = rt::Const::new(kHigherHalfMarkedCell);

pub const kWhiteCell: usize = 0;

pub static kWhiteCell_: rt::Const<usize> = rt::Const::new(kWhiteCell);

pub const kMarkedByte: u8 = 0xFF;

pub static kMarkedByte_: rt::Const<u8> = rt::Const::new(kMarkedByte);

pub const kUnmarkedByte: u8 = 0;

pub static kUnmarkedByte_: rt::Const<u8> = rt::Const::new(kUnmarkedByte);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_IsZeroInitialized_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_IsZeroInitialized_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_IsZeroInitialized_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_IsZeroInitialized_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_IsZeroInitialized_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_IsZeroInitialized_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_IsZeroInitialized_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_IsZeroInitialized_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_IsZeroInitialized_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_IsZeroInitialized_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_IsZeroInitialized_Test_vtable {
        destroy: NonAtomicBitmapTest_IsZeroInitialized_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_IsZeroInitialized_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_IsZeroInitialized_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_IsZeroInitialized_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NonAtomicBitmapTest_IsZeroInitialized_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // We require all tests to start from a zero-initialized bitmap. Manually
        // verify this invariant here.
        for i in 0..MarkingBitmap::kSize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"raw_bitmap()[i]".as_ptr(),
                    c"kUnmarkedByte".as_ptr(),
                    TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap).add(i),
                    kUnmarkedByte_.p(),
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
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            36,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static NonAtomicBitmapTest_IsZeroInitialized_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_IsZeroInitialized_Test_test_info_() {
    *NonAtomicBitmapTest_IsZeroInitialized_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99c9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsZeroInitialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    32,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                32,
            ),
            unique_ptr_99c9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_IsZeroInitialized_Test>>(
                    TestFactoryImpl::<NonAtomicBitmapTest_IsZeroInitialized_Test>::internal_new_13436(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_IsZeroInitialized_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_Cells_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_Cells_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_Cells_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_Cells_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_Cells_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_Cells_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_Cells_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_Cells_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_Cells_Test_VTABLE: rt::Const<(rt::VTable<NonAtomicBitmapTest_Cells_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonAtomicBitmapTest_Cells_Test_vtable {
            destroy: NonAtomicBitmapTest_Cells_Test::dtor,
            delete: |p0| unsafe {
                NonAtomicBitmapTest_Cells_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NonAtomicBitmapTest_Cells_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NonAtomicBitmapTest_Cells_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NonAtomicBitmapTest_Cells_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let bm = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        *MarkingBitmap::cells(bm).add(1) = kMarkedCell;
        let raw = TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap);
        let second_cell_base = MarkingBitmap::kBytesPerCell as i32;
        for i in 0..MarkingBitmap::kBytesPerCell as usize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"raw[second_cell_base + i]".as_ptr(),
                    c"kMarkedByte".as_ptr(),
                    raw.add((second_cell_base as usize).wrapping_add(i)),
                    kMarkedByte_.p(),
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
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }
}

pub static NonAtomicBitmapTest_Cells_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_Cells_Test_test_info_() {
    *NonAtomicBitmapTest_Cells_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e757);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Cells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                40,
            ),
            unique_ptr_e757::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_Cells_Test>>(TestFactoryImpl::<
                    NonAtomicBitmapTest_Cells_Test,
                >::internal_new_657bd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_Cells_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_CellsCount_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_CellsCount_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_CellsCount_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_CellsCount_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_CellsCount_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_CellsCount_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_CellsCount_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_CellsCount_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_CellsCount_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_CellsCount_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_CellsCount_Test_vtable {
        destroy: NonAtomicBitmapTest_CellsCount_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_CellsCount_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_CellsCount_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_CellsCount_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NonAtomicBitmapTest_CellsCount_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let last_cell_index = MarkingBitmap::kCellsCount - 1;
        *MarkingBitmap::cells(TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap)).add(last_cell_index) =
            kMarkedCell;
        // Manually verify on raw memory.
        let raw = TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap);
        for i in 0..MarkingBitmap::kSize {
            // Last cell should be set.
            if i >= MarkingBitmap::kSize - MarkingBitmap::kBytesPerCell as usize {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u8_u8(
                        &raw mut gtest_ar,
                        c"raw[i]".as_ptr(),
                        c"kMarkedByte".as_ptr(),
                        raw.add(i),
                        kMarkedByte_.p(),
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
                                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                                58,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_u8_u8(
                        &raw mut gtest_ar,
                        c"raw[i]".as_ptr(),
                        c"kUnmarkedByte".as_ptr(),
                        raw.add(i),
                        kUnmarkedByte_.p(),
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
                                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                                60,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
        }
    }
}

pub static NonAtomicBitmapTest_CellsCount_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_CellsCount_Test_test_info_() {
    *NonAtomicBitmapTest_CellsCount_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_29d3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CellsCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    50,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                50,
            ),
            unique_ptr_29d3::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_CellsCount_Test>>(TestFactoryImpl::<
                        NonAtomicBitmapTest_CellsCount_Test,
                    >::internal_new_86ab7(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_CellsCount_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_IsClean_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_IsClean_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_IsClean_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_IsClean_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_IsClean_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_IsClean_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_IsClean_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_IsClean_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_IsClean_Test_VTABLE: rt::Const<(rt::VTable<NonAtomicBitmapTest_IsClean_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonAtomicBitmapTest_IsClean_Test_vtable {
            destroy: NonAtomicBitmapTest_IsClean_Test::dtor,
            delete: |p0| unsafe {
                NonAtomicBitmapTest_IsClean_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NonAtomicBitmapTest_IsClean_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NonAtomicBitmapTest_IsClean_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NonAtomicBitmapTest_IsClean_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let bm = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingBitmap::IsClean(bm)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bm->IsClean()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *MarkingBitmap::cells(bm).add(0) = kMarkedCell;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(MarkingBitmap::IsClean(bm)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            __size_: 52,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bm->IsClean()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static NonAtomicBitmapTest_IsClean_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_IsClean_Test_test_info_() {
    *NonAtomicBitmapTest_IsClean_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c1a3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsClean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                65,
            ),
            unique_ptr_c1a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_IsClean_Test>>(TestFactoryImpl::<
                    NonAtomicBitmapTest_IsClean_Test,
                >::internal_new_791fa(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_IsClean_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

pub unsafe fn ClearTest(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    for i in 0..MarkingBitmap::kSize {
        *raw_bitmap.add(i) = 0xFF;
    }
    MarkingBitmap::Clear_0(bm);
    for i in 0..MarkingBitmap::kSize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"raw_bitmap[i]".as_ptr(),
                c"0".as_ptr(),
                raw_bitmap.add(i),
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub unsafe fn ClearRange1Test_0(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    *MarkingBitmap::cells(bm).add(0) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(1) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(2) = kMarkedCell;
    MarkingBitmap::ClearRange_0(bm, 0, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"bm->cells()[0]".as_ptr(),
            c"kWhiteCell".as_ptr(),
            MarkingBitmap::cells(bm).add(0),
            kWhiteCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    92,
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
            c"bm->cells()[1]".as_ptr(),
            c"kHigherHalfMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(1),
            kHigherHalfMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    93,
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
            c"bm->cells()[2]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(2),
            kMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    94,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn ClearRange1Test_1(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    *MarkingBitmap::cells(bm).add(0) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(1) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(2) = kMarkedCell;
    MarkingBitmap::ClearRange_1(bm, 0, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"bm->cells()[0]".as_ptr(),
            c"kWhiteCell".as_ptr(),
            MarkingBitmap::cells(bm).add(0),
            kWhiteCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    92,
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
            c"bm->cells()[1]".as_ptr(),
            c"kHigherHalfMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(1),
            kHigherHalfMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    93,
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
            c"bm->cells()[2]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(2),
            kMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    94,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn ClearRange2Test_0(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    *MarkingBitmap::cells(bm).add(0) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(1) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(2) = kMarkedCell;
    MarkingBitmap::ClearRange_0(
        bm,
        MarkingBitmap::kBitsPerCell,
        MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"bm->cells()[0]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(0),
            kMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    105,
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
            c"bm->cells()[1]".as_ptr(),
            c"kHigherHalfMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(1),
            kHigherHalfMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    106,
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
            c"bm->cells()[2]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(2),
            kMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    107,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn ClearRange2Test_1(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    *MarkingBitmap::cells(bm).add(0) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(1) = kMarkedCell;
    *MarkingBitmap::cells(bm).add(2) = kMarkedCell;
    MarkingBitmap::ClearRange_1(
        bm,
        MarkingBitmap::kBitsPerCell,
        MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(
            &raw mut gtest_ar,
            c"bm->cells()[0]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(0),
            kMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    105,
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
            c"bm->cells()[1]".as_ptr(),
            c"kHigherHalfMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(1),
            kHigherHalfMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    106,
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
            c"bm->cells()[2]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(2),
            kMarkedCell_.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    107,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_9.live(), a_8);
            }
        }
    }
}

pub unsafe fn SetAndClearRangeTest_0(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    for i in 0..3i32 {
        MarkingBitmap::SetRange_0(bm, i as u32, MarkingBitmap::kBitsPerCell.wrapping_add(i as u32));
        let _cmp = CmpEQImpl_usize_usize(*MarkingBitmap::cells(bm).add(0), usize::MAX.wrapping_shl(i as u32));
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[0] == std::numeric_limits<uintptr_t>::max() << i");
        let _cmp = CmpEQImpl_usize_u32(*MarkingBitmap::cells(bm).add(1), 1u32.wrapping_shl(i as u32).wrapping_sub(1));
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[1] == (1u << i) - 1");
        MarkingBitmap::ClearRange_0(bm, i as u32, MarkingBitmap::kBitsPerCell.wrapping_add(i as u32));
        let _cmp = CmpEQImpl_usize_u32(*MarkingBitmap::cells(bm).add(0), 0);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[0] == 0x0u");
        let _cmp = CmpEQImpl_usize_u32(*MarkingBitmap::cells(bm).add(1), 0);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[1] == 0x0u");
    }
}

pub unsafe fn SetAndClearRangeTest_1(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    for i in 0..3i32 {
        MarkingBitmap::SetRange_1(bm, i as u32, MarkingBitmap::kBitsPerCell.wrapping_add(i as u32));
        let _cmp = CmpEQImpl_usize_usize(*MarkingBitmap::cells(bm).add(0), usize::MAX.wrapping_shl(i as u32));
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[0] == std::numeric_limits<uintptr_t>::max() << i");
        let _cmp = CmpEQImpl_usize_u32(*MarkingBitmap::cells(bm).add(1), 1u32.wrapping_shl(i as u32).wrapping_sub(1));
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[1] == (1u << i) - 1");
        MarkingBitmap::ClearRange_1(bm, i as u32, MarkingBitmap::kBitsPerCell.wrapping_add(i as u32));
        let _cmp = CmpEQImpl_usize_u32(*MarkingBitmap::cells(bm).add(0), 0);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[0] == 0x0u");
        let _cmp = CmpEQImpl_usize_u32(*MarkingBitmap::cells(bm).add(1), 0);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[1] == 0x0u");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_Clear_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTest_Clear_Test),
    pub delete: unsafe fn(*mut AtomicBitmapTest_Clear_Test),
    pub SetUp: unsafe fn(*mut AtomicBitmapTest_Clear_Test),
    pub TearDown: unsafe fn(*mut AtomicBitmapTest_Clear_Test),
    pub TestBody: unsafe fn(*mut AtomicBitmapTest_Clear_Test),
    pub Setup: unsafe fn(*mut AtomicBitmapTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicBitmapTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<AtomicBitmapTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicBitmapTest_Clear_Test_vtable {
            destroy: AtomicBitmapTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                AtomicBitmapTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AtomicBitmapTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AtomicBitmapTest_Clear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const AtomicBitmapTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ClearTest(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static AtomicBitmapTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicBitmapTest_Clear_Test_test_info_() {
    *AtomicBitmapTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f2f3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                124,
            ),
            unique_ptr_f2f3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicBitmapTest_Clear_Test>>(TestFactoryImpl::<
                    AtomicBitmapTest_Clear_Test,
                >::internal_new_0b14c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicBitmapTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_Clear_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_Clear_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_Clear_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_Clear_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_Clear_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_Clear_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<NonAtomicBitmapTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonAtomicBitmapTest_Clear_Test_vtable {
            destroy: NonAtomicBitmapTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                NonAtomicBitmapTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: NonAtomicBitmapTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl NonAtomicBitmapTest_Clear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NonAtomicBitmapTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ClearTest(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NonAtomicBitmapTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_Clear_Test_test_info_() {
    *NonAtomicBitmapTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1aa0_d1aa0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    128,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                128,
            ),
            __Cr_unique_ptr_1aa0_d1aa0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_Clear_Test>>(TestFactoryImpl::<
                    NonAtomicBitmapTest_Clear_Test,
                >::internal_new_b0fbc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_ClearRange1_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_ClearRange1_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTest_ClearRange1_Test),
    pub delete: unsafe fn(*mut AtomicBitmapTest_ClearRange1_Test),
    pub SetUp: unsafe fn(*mut AtomicBitmapTest_ClearRange1_Test),
    pub TearDown: unsafe fn(*mut AtomicBitmapTest_ClearRange1_Test),
    pub TestBody: unsafe fn(*mut AtomicBitmapTest_ClearRange1_Test),
    pub Setup: unsafe fn(*mut AtomicBitmapTest_ClearRange1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicBitmapTest_ClearRange1_Test_VTABLE: rt::Const<
    (rt::VTable<AtomicBitmapTest_ClearRange1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicBitmapTest_ClearRange1_Test_vtable {
        destroy: AtomicBitmapTest_ClearRange1_Test::dtor,
        delete: |p0| unsafe {
            AtomicBitmapTest_ClearRange1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicBitmapTest_ClearRange1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicBitmapTest_ClearRange1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const AtomicBitmapTest_ClearRange1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ClearRange1Test_0(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static AtomicBitmapTest_ClearRange1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicBitmapTest_ClearRange1_Test_test_info_() {
    *AtomicBitmapTest_ClearRange1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ca0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearRange1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_2ca0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicBitmapTest_ClearRange1_Test>>(TestFactoryImpl::<
                    AtomicBitmapTest_ClearRange1_Test,
                >::internal_new_f6d0c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicBitmapTest_ClearRange1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_ClearRange1_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_ClearRange1_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_ClearRange1_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_ClearRange1_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_ClearRange1_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_ClearRange1_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_ClearRange1_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_ClearRange1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_ClearRange1_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_ClearRange1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_ClearRange1_Test_vtable {
        destroy: NonAtomicBitmapTest_ClearRange1_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_ClearRange1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_ClearRange1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_ClearRange1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NonAtomicBitmapTest_ClearRange1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ClearRange1Test_1(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NonAtomicBitmapTest_ClearRange1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_ClearRange1_Test_test_info_() {
    *NonAtomicBitmapTest_ClearRange1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b828);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearRange1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_b828::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_ClearRange1_Test>>(TestFactoryImpl::<
                        NonAtomicBitmapTest_ClearRange1_Test,
                    >::internal_new_28b20(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_ClearRange1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_ClearRange2_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_ClearRange2_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTest_ClearRange2_Test),
    pub delete: unsafe fn(*mut AtomicBitmapTest_ClearRange2_Test),
    pub SetUp: unsafe fn(*mut AtomicBitmapTest_ClearRange2_Test),
    pub TearDown: unsafe fn(*mut AtomicBitmapTest_ClearRange2_Test),
    pub TestBody: unsafe fn(*mut AtomicBitmapTest_ClearRange2_Test),
    pub Setup: unsafe fn(*mut AtomicBitmapTest_ClearRange2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicBitmapTest_ClearRange2_Test_VTABLE: rt::Const<
    (rt::VTable<AtomicBitmapTest_ClearRange2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicBitmapTest_ClearRange2_Test_vtable {
        destroy: AtomicBitmapTest_ClearRange2_Test::dtor,
        delete: |p0| unsafe {
            AtomicBitmapTest_ClearRange2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicBitmapTest_ClearRange2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicBitmapTest_ClearRange2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const AtomicBitmapTest_ClearRange2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ClearRange2Test_0(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static AtomicBitmapTest_ClearRange2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicBitmapTest_ClearRange2_Test_test_info_() {
    *AtomicBitmapTest_ClearRange2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1b8c_ef98399a61f91b8c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearRange2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                140,
            ),
            __Cr_unique_ptr_1b8c_ef98399a61f91b8c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicBitmapTest_ClearRange2_Test>>(TestFactoryImpl::<
                    AtomicBitmapTest_ClearRange2_Test,
                >::internal_new_5f016(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicBitmapTest_ClearRange2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_ClearRange2_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_ClearRange2_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_ClearRange2_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_ClearRange2_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_ClearRange2_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_ClearRange2_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_ClearRange2_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_ClearRange2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_ClearRange2_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_ClearRange2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_ClearRange2_Test_vtable {
        destroy: NonAtomicBitmapTest_ClearRange2_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_ClearRange2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_ClearRange2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_ClearRange2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NonAtomicBitmapTest_ClearRange2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        ClearRange2Test_1(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NonAtomicBitmapTest_ClearRange2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_ClearRange2_Test_test_info_() {
    *NonAtomicBitmapTest_ClearRange2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a57);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearRange2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    144,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                144,
            ),
            unique_ptr_2a57::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_ClearRange2_Test>>(TestFactoryImpl::<
                        NonAtomicBitmapTest_ClearRange2_Test,
                    >::internal_new_5147d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_ClearRange2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_SetAndClearRange_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTest_SetAndClearRange_Test_vtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTest_SetAndClearRange_Test),
    pub delete: unsafe fn(*mut AtomicBitmapTest_SetAndClearRange_Test),
    pub SetUp: unsafe fn(*mut AtomicBitmapTest_SetAndClearRange_Test),
    pub TearDown: unsafe fn(*mut AtomicBitmapTest_SetAndClearRange_Test),
    pub TestBody: unsafe fn(*mut AtomicBitmapTest_SetAndClearRange_Test),
    pub Setup: unsafe fn(*mut AtomicBitmapTest_SetAndClearRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AtomicBitmapTest_SetAndClearRange_Test_VTABLE: rt::Const<(
    rt::VTable<AtomicBitmapTest_SetAndClearRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicBitmapTest_SetAndClearRange_Test_vtable {
        destroy: AtomicBitmapTest_SetAndClearRange_Test::dtor,
        delete: |p0| unsafe {
            AtomicBitmapTest_SetAndClearRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AtomicBitmapTest_SetAndClearRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AtomicBitmapTest_SetAndClearRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const AtomicBitmapTest_SetAndClearRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SetAndClearRangeTest_0(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static AtomicBitmapTest_SetAndClearRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AtomicBitmapTest_SetAndClearRange_Test_test_info_() {
    *AtomicBitmapTest_SetAndClearRange_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9648);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SetAndClearRange".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        148,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithMarkingBitmap(),
                SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    148,
                ),
                SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    148,
                ),
                unique_ptr_9648::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AtomicBitmapTest_SetAndClearRange_Test>>(
                        TestFactoryImpl::<AtomicBitmapTest_SetAndClearRange_Test>::internal_new_6375f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AtomicBitmapTest_SetAndClearRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_SetAndClearRange_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_SetAndClearRange_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_SetAndClearRange_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_SetAndClearRange_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_SetAndClearRange_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_SetAndClearRange_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_SetAndClearRange_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_SetAndClearRange_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_SetAndClearRange_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_SetAndClearRange_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_SetAndClearRange_Test_vtable {
        destroy: NonAtomicBitmapTest_SetAndClearRange_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_SetAndClearRange_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_SetAndClearRange_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_SetAndClearRange_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NonAtomicBitmapTest_SetAndClearRange_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        SetAndClearRangeTest_1(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NonAtomicBitmapTest_SetAndClearRange_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_SetAndClearRange_Test_test_info_() {
    *NonAtomicBitmapTest_SetAndClearRange_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_fedb);
            <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SetAndClearRange".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        152,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithMarkingBitmap(),
                SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    152,
                ),
                SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    152,
                ),
                unique_ptr_fedb::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_SetAndClearRange_Test>>(
                        TestFactoryImpl::<NonAtomicBitmapTest_SetAndClearRange_Test>::internal_new_a7b27(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NonAtomicBitmapTest_SetAndClearRange_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

/// AllBitsSetInRange() and AllBitsClearInRange() are only used when verifying
/// the heap on the main thread so they don't have atomic implementations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_ClearMultipleRanges_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_ClearMultipleRanges_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_ClearMultipleRanges_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_ClearMultipleRanges_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_ClearMultipleRanges_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_ClearMultipleRanges_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_ClearMultipleRanges_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_ClearMultipleRanges_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_ClearMultipleRanges_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_ClearMultipleRanges_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_ClearMultipleRanges_Test_vtable {
        destroy: NonAtomicBitmapTest_ClearMultipleRanges_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_ClearMultipleRanges_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_ClearMultipleRanges_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_ClearMultipleRanges_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NonAtomicBitmapTest_ClearMultipleRanges_Test_VTABLE.0.0.slots as *const rt::Table;
        // AllBitsSetInRange() and AllBitsClearInRange() are only used when verifying
        // the heap on the main thread so they don't have atomic implementations.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let bm = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        MarkingBitmap::SetRange_1(bm, 0, MarkingBitmap::kBitsPerCell * 3);
        rt::check!(
            MarkingBitmap::AllBitsSetInRange(bm, 0, MarkingBitmap::kBitsPerCell),
            V8_Fatal,
            c"bm->AllBitsSetInRange(0, MarkingBitmap::kBitsPerCell)"
        );
        MarkingBitmap::ClearRange_1(bm, MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell);
        MarkingBitmap::ClearRange_1(
            bm,
            MarkingBitmap::kBitsPerCell,
            MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2,
        );
        MarkingBitmap::ClearRange_1(bm, MarkingBitmap::kBitsPerCell * 2 + 8, MarkingBitmap::kBitsPerCell * 2 + 16);
        MarkingBitmap::ClearRange_1(bm, MarkingBitmap::kBitsPerCell * 2 + 24, MarkingBitmap::kBitsPerCell * 3);
        let _cmp = CmpEQImpl_usize_usize(*MarkingBitmap::cells(bm).add(0), kLowerHalfMarkedCell);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[0] == kLowerHalfMarkedCell");
        rt::check!(
            MarkingBitmap::AllBitsSetInRange(bm, 0, MarkingBitmap::kBitsPerCell / 2),
            V8_Fatal,
            c"bm->AllBitsSetInRange(0, MarkingBitmap::kBitsPerCell / 2)"
        );
        rt::check!(
            MarkingBitmap::AllBitsClearInRange(bm, MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell),
            V8_Fatal,
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell)"
        );
        let _cmp = CmpEQImpl_usize_usize(*MarkingBitmap::cells(bm).add(1), kHigherHalfMarkedCell);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[1] == kHigherHalfMarkedCell");
        rt::check!(MarkingBitmap::AllBitsClearInRange(bm, MarkingBitmap::kBitsPerCell, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2), V8_Fatal, c"bm->AllBitsClearInRange( MarkingBitmap::kBitsPerCell, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2)");
        rt::check!(MarkingBitmap::AllBitsSetInRange(bm, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell * 2), V8_Fatal, c"bm->AllBitsSetInRange( MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell * 2)");
        let _cmp = CmpEQImpl_usize_usize(*MarkingBitmap::cells(bm).add(2), 0x00FF00FF);
        rt::check!(_cmp, V8_Fatal, c"bm->cells()[2] == static_cast<MarkBit::CellType>(0x00FF00FFu)");
        rt::check!(
            MarkingBitmap::AllBitsSetInRange(bm, MarkingBitmap::kBitsPerCell * 2, MarkingBitmap::kBitsPerCell * 2 + 8),
            V8_Fatal,
            c"bm->AllBitsSetInRange(MarkingBitmap::kBitsPerCell * 2, MarkingBitmap::kBitsPerCell * 2 + 8)"
        );
        rt::check!(
            MarkingBitmap::AllBitsClearInRange(
                bm,
                MarkingBitmap::kBitsPerCell * 2 + 8,
                MarkingBitmap::kBitsPerCell * 2 + 16
            ),
            V8_Fatal,
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell * 2 + 8, MarkingBitmap::kBitsPerCell * 2 + 16)"
        );
        rt::check!(
            MarkingBitmap::AllBitsSetInRange(
                bm,
                MarkingBitmap::kBitsPerCell * 2 + 16,
                MarkingBitmap::kBitsPerCell * 2 + 24
            ),
            V8_Fatal,
            c"bm->AllBitsSetInRange(MarkingBitmap::kBitsPerCell * 2 + 16, MarkingBitmap::kBitsPerCell * 2 + 24)"
        );
        rt::check!(
            MarkingBitmap::AllBitsClearInRange(
                bm,
                MarkingBitmap::kBitsPerCell * 2 + 24,
                MarkingBitmap::kBitsPerCell * 3
            ),
            V8_Fatal,
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell * 2 + 24, MarkingBitmap::kBitsPerCell * 3)"
        );
    }
}

pub static NonAtomicBitmapTest_ClearMultipleRanges_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_ClearMultipleRanges_Test_test_info_() {
    *NonAtomicBitmapTest_ClearMultipleRanges_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6d8a_76d8a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClearMultipleRanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                159,
            ),
            __Cr_unique_ptr_6d8a_76d8a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_ClearMultipleRanges_Test>>(
                    TestFactoryImpl::<NonAtomicBitmapTest_ClearMultipleRanges_Test>::internal_new_f0c12(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_ClearMultipleRanges_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_TransitionMarkBit_Test {
    pub base: TestWithMarkingBitmap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTest_TransitionMarkBit_Test_vtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTest_TransitionMarkBit_Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTest_TransitionMarkBit_Test),
    pub SetUp: unsafe fn(*mut NonAtomicBitmapTest_TransitionMarkBit_Test),
    pub TearDown: unsafe fn(*mut NonAtomicBitmapTest_TransitionMarkBit_Test),
    pub TestBody: unsafe fn(*mut NonAtomicBitmapTest_TransitionMarkBit_Test),
    pub Setup: unsafe fn(*mut NonAtomicBitmapTest_TransitionMarkBit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NonAtomicBitmapTest_TransitionMarkBit_Test_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTest_TransitionMarkBit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTest_TransitionMarkBit_Test_vtable {
        destroy: NonAtomicBitmapTest_TransitionMarkBit_Test::dtor,
        delete: |p0| unsafe {
            NonAtomicBitmapTest_TransitionMarkBit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NonAtomicBitmapTest_TransitionMarkBit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NonAtomicBitmapTest_TransitionMarkBit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithMarkingBitmap::ctor(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NonAtomicBitmapTest_TransitionMarkBit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let bitmap = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        let kLocationsSize: i32 = 3;
        let mut position: [i32; 3] = [
            (MarkingBitmap::kBitsPerCell - 2) as i32,
            (MarkingBitmap::kBitsPerCell - 1) as i32,
            MarkingBitmap::kBitsPerCell as i32,
        ];
        for i in 0..kLocationsSize {
            let mut mark_bit = MarkingBitmap::MarkBitFromIndexForTesting(
                bitmap,
                *(&raw mut position as *mut i32).offset(i as isize) as u32,
            );
            rt::check!(!mark_bit.Get_1(), V8_Fatal, c"!mark_bit.template Get<AccessMode::NON_ATOMIC>()");
            rt::check!(MarkBit::Set_1(&raw mut mark_bit), V8_Fatal, c"mark_bit.template Set<AccessMode::NON_ATOMIC>()");
            rt::check!(mark_bit.Get_1(), V8_Fatal, c"mark_bit.template Get<AccessMode::NON_ATOMIC>()");
            rt::check!(MarkBit::Clear(&raw mut mark_bit), V8_Fatal, c"mark_bit.Clear()");
            rt::check!(!mark_bit.Get_1(), V8_Fatal, c"!mark_bit.template Get<AccessMode::NON_ATOMIC>()");
        }
    }
}

pub static NonAtomicBitmapTest_TransitionMarkBit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NonAtomicBitmapTest_TransitionMarkBit_Test_test_info_() {
    *NonAtomicBitmapTest_TransitionMarkBit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ccca);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TransitionMarkBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            GetTypeId_TestWithMarkingBitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                199,
            ),
            unique_ptr_ccca::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NonAtomicBitmapTest_TransitionMarkBit_Test>>(
                    TestFactoryImpl::<NonAtomicBitmapTest_TransitionMarkBit_Test>::internal_new_3bada(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTest_TransitionMarkBit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithMarkingBitmap::dtor(this as *mut TestWithMarkingBitmap); }
}
