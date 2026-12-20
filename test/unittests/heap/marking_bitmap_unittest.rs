// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-bitmap-unittest.cc

use crate::lib::memory::{
    UniquePtrAtomicBitmapTestClearRange1Test, UniquePtrAtomicBitmapTestClearRange2Test,
    UniquePtrAtomicBitmapTestClearTest, UniquePtrAtomicBitmapTestSetAndClearRangeTest,
    UniquePtrNonAtomicBitmapTestCellsCountTest, UniquePtrNonAtomicBitmapTestCellsTest,
    UniquePtrNonAtomicBitmapTestClearMultipleRangesTest, UniquePtrNonAtomicBitmapTestClearRange1Test,
    UniquePtrNonAtomicBitmapTestClearRange2Test, UniquePtrNonAtomicBitmapTestClearTest,
    UniquePtrNonAtomicBitmapTestIsCleanTest, UniquePtrNonAtomicBitmapTestIsZeroInitializedTest,
    UniquePtrNonAtomicBitmapTestSetAndClearRangeTest, UniquePtrNonAtomicBitmapTestTransitionMarkBitTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_usize_2, v8_fatal};
use crate::src::common::globals::AccessMode;
use crate::src::copies::base::logging::cmp_eq_impl_u32;
use crate::src::heap::marking::{
    ClearBitsInCell, ClearCellRangeRelaxed, MarkBit, MarkingBitmap, SetBitsInCell, SetCellRangeRelaxed,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_marking_bitmap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithMarkingBitmap {
    pub base: Test,
    pub bitmap: MarkingBitmap,
}

impl TestWithMarkingBitmap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TEST_WITH_MARKING_BITMAP_VTABLE.0.0.slots as *const rt::Table;
        MarkingBitmap::construct(&raw mut (*this).bitmap);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    #[inline]
    pub unsafe fn raw_bitmap(this: *mut Self) -> *mut u8 { Self::bitmap(this) as *mut u8 }

    #[inline]
    pub unsafe fn bitmap(this: *mut Self) -> *mut MarkingBitmap { &raw mut (*this).bitmap }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithMarkingBitmapVtable {
    pub destroy: unsafe fn(*mut TestWithMarkingBitmap),
    pub delete: unsafe fn(*mut TestWithMarkingBitmap),
    pub set_up: unsafe fn(*mut TestWithMarkingBitmap),
    pub tear_down: unsafe fn(*mut TestWithMarkingBitmap),
    pub test_body: unsafe fn(*mut TestWithMarkingBitmap),
    pub setup: unsafe fn(*mut TestWithMarkingBitmap) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_MARKING_BITMAP_VTABLE: rt::Const<(rt::VTable<TestWithMarkingBitmapVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithMarkingBitmapVtable {
            destroy: TestWithMarkingBitmap::destroy,
            delete: |p0| unsafe {
                TestWithMarkingBitmap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub const MARKED_CELL: usize = usize::MAX;

pub static MARKED_CELL_STATIC: rt::Const<usize> = rt::Const::new(MARKED_CELL);

pub const LOWER_HALF_MARKED_CELL: usize = MARKED_CELL >> (size_of::<usize>() * 8 / 2);

pub const HIGHER_HALF_MARKED_CELL: usize = !LOWER_HALF_MARKED_CELL;

pub static HIGHER_HALF_MARKED_CELL_STATIC: rt::Const<usize> = rt::Const::new(HIGHER_HALF_MARKED_CELL);

pub const WHITE_CELL: usize = 0;

pub static WHITE_CELL_STATIC: rt::Const<usize> = rt::Const::new(WHITE_CELL);

pub const MARKED_BYTE: u8 = 0xFF;

pub static MARKED_BYTE_STATIC: rt::Const<u8> = rt::Const::new(MARKED_BYTE);

pub const UNMARKED_BYTE: u8 = 0;

pub static UNMARKED_BYTE_STATIC: rt::Const<u8> = rt::Const::new(UNMARKED_BYTE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestIsZeroInitializedTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestIsZeroInitializedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // We require all tests to start from a zero-initialized bitmap. Manually
        // verify this invariant here.
        for i in 0..MarkingBitmap::SIZE {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, u8>(
                    &raw mut gtest_ar,
                    c"raw_bitmap()[i]".as_ptr(),
                    c"kUnmarkedByte".as_ptr(),
                    TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap).add(i),
                    UNMARKED_BYTE_STATIC.p(),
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
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            36,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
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
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestIsZeroInitializedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsZeroInitialized".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                32,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                32,
            ),
            UniquePtrNonAtomicBitmapTestIsZeroInitializedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestIsZeroInitializedTest>>(TestFactoryImplVtable::<NonAtomicBitmapTestIsZeroInitializedTest>::new_non_atomic_bitmap_test_is_zero_initialized_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestIsZeroInitializedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_IS_ZERO_INITIALIZED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestIsZeroInitializedTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestIsZeroInitializedTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestIsZeroInitializedTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestIsZeroInitializedTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestIsZeroInitializedTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestIsZeroInitializedTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestIsZeroInitializedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_IS_ZERO_INITIALIZED_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestIsZeroInitializedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestIsZeroInitializedTestVtable {
        destroy: NonAtomicBitmapTestIsZeroInitializedTest::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestIsZeroInitializedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestIsZeroInitializedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestCellsTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestCellsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let bm = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        *MarkingBitmap::cells(bm).add(1) = MARKED_CELL;
        let raw = TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap);
        let second_cell_base = MarkingBitmap::BYTES_PER_CELL as i32;
        for i in 0..MarkingBitmap::BYTES_PER_CELL as usize {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, u8>(
                    &raw mut gtest_ar,
                    c"raw[second_cell_base + i]".as_ptr(),
                    c"kMarkedByte".as_ptr(),
                    raw.add(second_cell_base as usize + i),
                    MARKED_BYTE_STATIC.p(),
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
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CELLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_cells_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CELLS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestCellsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Cells".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrNonAtomicBitmapTestCellsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestCellsTest>>(
                    TestFactoryImplVtable::<NonAtomicBitmapTestCellsTest>::new_non_atomic_bitmap_test_cells_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestCellsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NON_ATOMIC_BITMAP_TEST_CELLS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestCellsTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestCellsTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestCellsTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestCellsTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestCellsTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestCellsTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestCellsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_CELLS_TEST_VTABLE: rt::Const<(rt::VTable<NonAtomicBitmapTestCellsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonAtomicBitmapTestCellsTestVtable {
            destroy: NonAtomicBitmapTestCellsTest::destroy,
            delete: |p0| unsafe {
                NonAtomicBitmapTestCellsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NonAtomicBitmapTestCellsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestCellsCountTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestCellsCountTest {
    pub unsafe fn test_body(this: *mut Self) {
        let last_cell_index = MarkingBitmap::CELLS_COUNT - 1;
        *MarkingBitmap::cells(TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap)).add(last_cell_index) =
            MARKED_CELL;
        // Manually verify on raw memory.
        let raw = TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap);
        for i in 0..MarkingBitmap::SIZE {
            // Last cell should be set.
            if i >= MarkingBitmap::SIZE - MarkingBitmap::BYTES_PER_CELL as usize {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u8, u8>(
                        &raw mut gtest_ar,
                        c"raw[i]".as_ptr(),
                        c"kMarkedByte".as_ptr(),
                        raw.add(i),
                        MARKED_BYTE_STATIC.p(),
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
                                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                                58,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u8, u8>(
                        &raw mut gtest_ar,
                        c"raw[i]".as_ptr(),
                        c"kUnmarkedByte".as_ptr(),
                        raw.add(i),
                        UNMARKED_BYTE_STATIC.p(),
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
                                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                                60,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_cells_count_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestCellsCountTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CellsCount".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                50,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                50,
            ),
            UniquePtrNonAtomicBitmapTestCellsCountTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestCellsCountTest>>(TestFactoryImplVtable::<NonAtomicBitmapTestCellsCountTest>::new_non_atomic_bitmap_test_cells_count_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestCellsCountTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestCellsCountTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestCellsCountTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestCellsCountTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestCellsCountTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestCellsCountTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestCellsCountTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestCellsCountTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestCellsCountTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestCellsCountTestVtable {
        destroy: NonAtomicBitmapTestCellsCountTest::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestCellsCountTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestCellsCountTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestIsCleanTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestIsCleanTest {
    pub unsafe fn test_body(this: *mut Self) {
        let bm = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingBitmap::is_clean(bm)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bm->IsClean()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *MarkingBitmap::cells(bm).add(0) = MARKED_CELL;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(MarkingBitmap::is_clean(bm)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                            __size: 52,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"bm->IsClean()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_is_clean_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestIsCleanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IsClean".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                65,
            ),
            UniquePtrNonAtomicBitmapTestIsCleanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestIsCleanTest>>(
                    TestFactoryImplVtable::<NonAtomicBitmapTestIsCleanTest>::new_non_atomic_bitmap_test_is_clean_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestIsCleanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestIsCleanTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestIsCleanTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestIsCleanTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestIsCleanTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestIsCleanTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestIsCleanTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestIsCleanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_VTABLE: rt::Const<(rt::VTable<NonAtomicBitmapTestIsCleanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonAtomicBitmapTestIsCleanTestVtable {
            destroy: NonAtomicBitmapTestIsCleanTest::destroy,
            delete: |p0| unsafe {
                NonAtomicBitmapTestIsCleanTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NonAtomicBitmapTestIsCleanTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub unsafe fn clear_test(raw_bitmap: *mut u8, bm: *mut MarkingBitmap) {
    for i in 0..MarkingBitmap::SIZE {
        *raw_bitmap.add(i) = 0xFF;
    }
    MarkingBitmap::clear_atomic(bm);
    for i in 0..MarkingBitmap::SIZE {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"raw_bitmap[i]".as_ptr(),
                c"0".as_ptr(),
                raw_bitmap.add(i),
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn clear_range1_test<const ACCESS_MODE: i32>(raw_bitmap: *mut u8, bm: *mut MarkingBitmap)
where
    MarkingBitmap: ClearBitsInCell<ACCESS_MODE> + ClearCellRangeRelaxed<ACCESS_MODE>,
{
    *MarkingBitmap::cells(bm).add(0) = MARKED_CELL;
    *MarkingBitmap::cells(bm).add(1) = MARKED_CELL;
    *MarkingBitmap::cells(bm).add(2) = MARKED_CELL;
    MarkingBitmap::clear_range::<ACCESS_MODE>(bm, 0, MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"bm->cells()[0]".as_ptr(),
            c"kWhiteCell".as_ptr(),
            MarkingBitmap::cells(bm).add(0),
            WHITE_CELL_STATIC.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    92,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"bm->cells()[1]".as_ptr(),
            c"kHigherHalfMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(1),
            HIGHER_HALF_MARKED_CELL_STATIC.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    93,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"bm->cells()[2]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(2),
            MARKED_CELL_STATIC.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    94,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn clear_range2_test<const ACCESS_MODE: i32>(raw_bitmap: *mut u8, bm: *mut MarkingBitmap)
where
    MarkingBitmap: ClearBitsInCell<ACCESS_MODE> + ClearCellRangeRelaxed<ACCESS_MODE>,
{
    *MarkingBitmap::cells(bm).add(0) = MARKED_CELL;
    *MarkingBitmap::cells(bm).add(1) = MARKED_CELL;
    *MarkingBitmap::cells(bm).add(2) = MARKED_CELL;
    MarkingBitmap::clear_range::<ACCESS_MODE>(
        bm,
        MarkingBitmap::BITS_PER_CELL,
        MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2,
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"bm->cells()[0]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(0),
            MARKED_CELL_STATIC.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    105,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"bm->cells()[1]".as_ptr(),
            c"kHigherHalfMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(1),
            HIGHER_HALF_MARKED_CELL_STATIC.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    106,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, usize>(
            &raw mut gtest_ar,
            c"bm->cells()[2]".as_ptr(),
            c"kMarkedCell".as_ptr(),
            MarkingBitmap::cells(bm).add(2),
            MARKED_CELL_STATIC.p(),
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
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    107,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn set_and_clear_range_test<const ACCESS_MODE: i32>(raw_bitmap: *mut u8, bm: *mut MarkingBitmap)
where
    MarkingBitmap: SetBitsInCell<ACCESS_MODE>
        + SetCellRangeRelaxed<ACCESS_MODE>
        + ClearBitsInCell<ACCESS_MODE>
        + ClearCellRangeRelaxed<ACCESS_MODE>,
{
    for i in 0..3i32 {
        MarkingBitmap::set_range::<ACCESS_MODE>(bm, i as u32, MarkingBitmap::BITS_PER_CELL + i as u32);
        check_eq_3!(
            *MarkingBitmap::cells(bm).add(0),
            usize::MAX << i,
            c"bm->cells()[0] == std::numeric_limits<uintptr_t>::max() << i"
        );
        let _cmp = cmp_eq_impl_u32(*MarkingBitmap::cells(bm).add(1), (1 << i) - 1);
        rt::check!(_cmp, v8_fatal, c"bm->cells()[1] == (1u << i) - 1");
        MarkingBitmap::clear_range::<ACCESS_MODE>(bm, i as u32, MarkingBitmap::BITS_PER_CELL + i as u32);
        let _cmp = cmp_eq_impl_u32(*MarkingBitmap::cells(bm).add(0), 0);
        rt::check!(_cmp, v8_fatal, c"bm->cells()[0] == 0x0u");
        let _cmp = cmp_eq_impl_u32(*MarkingBitmap::cells(bm).add(1), 0);
        rt::check!(_cmp, v8_fatal, c"bm->cells()[1] == 0x0u");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearTest {
    pub base: TestWithMarkingBitmap,
}

impl AtomicBitmapTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        clear_test(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_clear_test_test_info() {
    *ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrAtomicBitmapTestClearTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Clear".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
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
                get_type_id_test_with_marking_bitmap(),
                SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    124,
                ),
                SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                    124,
                ),
                UniquePtrAtomicBitmapTestClearTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicBitmapTestClearTest>>(
                        TestFactoryImplVtable::<AtomicBitmapTestClearTest>::new_atomic_bitmap_test_clear_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AtomicBitmapTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const ATOMIC_BITMAP_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearTestVtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTestClearTest),
    pub delete: unsafe fn(*mut AtomicBitmapTestClearTest),
    pub set_up: unsafe fn(*mut AtomicBitmapTestClearTest),
    pub tear_down: unsafe fn(*mut AtomicBitmapTestClearTest),
    pub test_body: unsafe fn(*mut AtomicBitmapTestClearTest),
    pub setup: unsafe fn(*mut AtomicBitmapTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_BITMAP_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<AtomicBitmapTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AtomicBitmapTestClearTestVtable {
            destroy: AtomicBitmapTestClearTest::destroy,
            delete: |p0| unsafe {
                AtomicBitmapTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AtomicBitmapTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        clear_test(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestClearTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                128,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                128,
            ),
            UniquePtrNonAtomicBitmapTestClearTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestClearTest>>(
                    TestFactoryImplVtable::<NonAtomicBitmapTestClearTest>::new_non_atomic_bitmap_test_clear_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestClearTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestClearTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestClearTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestClearTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestClearTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<NonAtomicBitmapTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NonAtomicBitmapTestClearTestVtable {
            destroy: NonAtomicBitmapTestClearTest::destroy,
            delete: |p0| unsafe {
                NonAtomicBitmapTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: NonAtomicBitmapTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearRange1Test {
    pub base: TestWithMarkingBitmap,
}

impl AtomicBitmapTestClearRange1Test {
    pub unsafe fn test_body(this: *mut Self) {
        clear_range1_test::<{ AccessMode::ATOMIC as i32 }>(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_clear_range1_test_test_info() {
    *ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicBitmapTestClearRange1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearRange1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrAtomicBitmapTestClearRange1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicBitmapTestClearRange1Test>>(
                    TestFactoryImplVtable::<AtomicBitmapTestClearRange1Test>::new_atomic_bitmap_test_clear_range1_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicBitmapTestClearRange1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearRange1TestVtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTestClearRange1Test),
    pub delete: unsafe fn(*mut AtomicBitmapTestClearRange1Test),
    pub set_up: unsafe fn(*mut AtomicBitmapTestClearRange1Test),
    pub tear_down: unsafe fn(*mut AtomicBitmapTestClearRange1Test),
    pub test_body: unsafe fn(*mut AtomicBitmapTestClearRange1Test),
    pub setup: unsafe fn(*mut AtomicBitmapTestClearRange1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_VTABLE: rt::Const<
    (rt::VTable<AtomicBitmapTestClearRange1TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicBitmapTestClearRange1TestVtable {
        destroy: AtomicBitmapTestClearRange1Test::destroy,
        delete: |p0| unsafe {
            AtomicBitmapTestClearRange1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicBitmapTestClearRange1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearRange1Test {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestClearRange1Test {
    pub unsafe fn test_body(this: *mut Self) {
        clear_range1_test::<{ AccessMode::NON_ATOMIC as i32 }>(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_range1_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestClearRange1Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearRange1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                136,
            ),
            UniquePtrNonAtomicBitmapTestClearRange1Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestClearRange1Test>>(TestFactoryImplVtable::<NonAtomicBitmapTestClearRange1Test>::new_non_atomic_bitmap_test_clear_range1_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestClearRange1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearRange1TestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestClearRange1Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestClearRange1Test),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestClearRange1Test),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestClearRange1Test),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestClearRange1Test),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestClearRange1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestClearRange1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestClearRange1TestVtable {
        destroy: NonAtomicBitmapTestClearRange1Test::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestClearRange1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestClearRange1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearRange2Test {
    pub base: TestWithMarkingBitmap,
}

impl AtomicBitmapTestClearRange2Test {
    pub unsafe fn test_body(this: *mut Self) {
        clear_range2_test::<{ AccessMode::ATOMIC as i32 }>(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_clear_range2_test_test_info() {
    *ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicBitmapTestClearRange2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearRange2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrAtomicBitmapTestClearRange2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicBitmapTestClearRange2Test>>(
                    TestFactoryImplVtable::<AtomicBitmapTestClearRange2Test>::new_atomic_bitmap_test_clear_range2_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicBitmapTestClearRange2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr = &raw const ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearRange2TestVtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTestClearRange2Test),
    pub delete: unsafe fn(*mut AtomicBitmapTestClearRange2Test),
    pub set_up: unsafe fn(*mut AtomicBitmapTestClearRange2Test),
    pub tear_down: unsafe fn(*mut AtomicBitmapTestClearRange2Test),
    pub test_body: unsafe fn(*mut AtomicBitmapTestClearRange2Test),
    pub setup: unsafe fn(*mut AtomicBitmapTestClearRange2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_VTABLE: rt::Const<
    (rt::VTable<AtomicBitmapTestClearRange2TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicBitmapTestClearRange2TestVtable {
        destroy: AtomicBitmapTestClearRange2Test::destroy,
        delete: |p0| unsafe {
            AtomicBitmapTestClearRange2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicBitmapTestClearRange2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearRange2Test {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestClearRange2Test {
    pub unsafe fn test_body(this: *mut Self) {
        clear_range2_test::<{ AccessMode::NON_ATOMIC as i32 }>(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_range2_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestClearRange2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearRange2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                144,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                144,
            ),
            UniquePtrNonAtomicBitmapTestClearRange2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestClearRange2Test>>(TestFactoryImplVtable::<NonAtomicBitmapTestClearRange2Test>::new_non_atomic_bitmap_test_clear_range2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestClearRange2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearRange2TestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestClearRange2Test),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestClearRange2Test),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestClearRange2Test),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestClearRange2Test),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestClearRange2Test),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestClearRange2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestClearRange2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestClearRange2TestVtable {
        destroy: NonAtomicBitmapTestClearRange2Test::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestClearRange2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestClearRange2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestSetAndClearRangeTest {
    pub base: TestWithMarkingBitmap,
}

impl AtomicBitmapTestSetAndClearRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        set_and_clear_range_test::<{ AccessMode::ATOMIC as i32 }>(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_set_and_clear_range_test_test_info() {
    *ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAtomicBitmapTestSetAndClearRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetAndClearRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrAtomicBitmapTestSetAndClearRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AtomicBitmapTestSetAndClearRangeTest>>(TestFactoryImplVtable::<AtomicBitmapTestSetAndClearRangeTest>::new_atomic_bitmap_test_set_and_clear_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AtomicBitmapTestSetAndClearRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestSetAndClearRangeTestVtable {
    pub destroy: unsafe fn(*mut AtomicBitmapTestSetAndClearRangeTest),
    pub delete: unsafe fn(*mut AtomicBitmapTestSetAndClearRangeTest),
    pub set_up: unsafe fn(*mut AtomicBitmapTestSetAndClearRangeTest),
    pub tear_down: unsafe fn(*mut AtomicBitmapTestSetAndClearRangeTest),
    pub test_body: unsafe fn(*mut AtomicBitmapTestSetAndClearRangeTest),
    pub setup: unsafe fn(*mut AtomicBitmapTestSetAndClearRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<AtomicBitmapTestSetAndClearRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AtomicBitmapTestSetAndClearRangeTestVtable {
        destroy: AtomicBitmapTestSetAndClearRangeTest::destroy,
        delete: |p0| unsafe {
            AtomicBitmapTestSetAndClearRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AtomicBitmapTestSetAndClearRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestSetAndClearRangeTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestSetAndClearRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        set_and_clear_range_test::<{ AccessMode::NON_ATOMIC as i32 }>(
            TestWithMarkingBitmap::raw_bitmap(this as *mut TestWithMarkingBitmap),
            TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap),
        );
    }
}

pub static NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_set_and_clear_range_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestSetAndClearRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetAndClearRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrNonAtomicBitmapTestSetAndClearRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestSetAndClearRangeTest>>(TestFactoryImplVtable::<NonAtomicBitmapTestSetAndClearRangeTest>::new_non_atomic_bitmap_test_set_and_clear_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestSetAndClearRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestSetAndClearRangeTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestSetAndClearRangeTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestSetAndClearRangeTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestSetAndClearRangeTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestSetAndClearRangeTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestSetAndClearRangeTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestSetAndClearRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestSetAndClearRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestSetAndClearRangeTestVtable {
        destroy: NonAtomicBitmapTestSetAndClearRangeTest::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestSetAndClearRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestSetAndClearRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// all_bits_set_in_range() and all_bits_clear_in_range() are only used when verifying
/// the heap on the main thread so they don't have atomic implementations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearMultipleRangesTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestClearMultipleRangesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let bm = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        MarkingBitmap::set_range::<{ AccessMode::NON_ATOMIC as i32 }>(bm, 0, MarkingBitmap::BITS_PER_CELL * 3);
        check!(
            MarkingBitmap::all_bits_set_in_range(bm, 0, MarkingBitmap::BITS_PER_CELL),
            c"bm->AllBitsSetInRange(0, MarkingBitmap::kBitsPerCell)"
        );
        MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            bm,
            MarkingBitmap::BITS_PER_CELL / 2,
            MarkingBitmap::BITS_PER_CELL,
        );
        MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            bm,
            MarkingBitmap::BITS_PER_CELL,
            MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2,
        );
        MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            bm,
            MarkingBitmap::BITS_PER_CELL * 2 + 8,
            MarkingBitmap::BITS_PER_CELL * 2 + 16,
        );
        MarkingBitmap::clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            bm,
            MarkingBitmap::BITS_PER_CELL * 2 + 24,
            MarkingBitmap::BITS_PER_CELL * 3,
        );
        let _cmp = cmp_eq_impl_usize_2(*MarkingBitmap::cells(bm).add(0), LOWER_HALF_MARKED_CELL);
        rt::check!(_cmp, v8_fatal, c"bm->cells()[0] == kLowerHalfMarkedCell");
        check!(
            MarkingBitmap::all_bits_set_in_range(bm, 0, MarkingBitmap::BITS_PER_CELL / 2),
            c"bm->AllBitsSetInRange(0, MarkingBitmap::kBitsPerCell / 2)"
        );
        check!(
            MarkingBitmap::all_bits_clear_in_range(bm, MarkingBitmap::BITS_PER_CELL / 2, MarkingBitmap::BITS_PER_CELL),
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell)"
        );
        let _cmp = cmp_eq_impl_usize_2(*MarkingBitmap::cells(bm).add(1), HIGHER_HALF_MARKED_CELL);
        rt::check!(_cmp, v8_fatal, c"bm->cells()[1] == kHigherHalfMarkedCell");
        check!(MarkingBitmap::all_bits_clear_in_range(bm, MarkingBitmap::BITS_PER_CELL, MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2), c"bm->AllBitsClearInRange( MarkingBitmap::kBitsPerCell, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2)");
        check!(MarkingBitmap::all_bits_set_in_range(bm, MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2, MarkingBitmap::BITS_PER_CELL * 2), c"bm->AllBitsSetInRange( MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell * 2)");
        check_eq_3!(
            *MarkingBitmap::cells(bm).add(2),
            0x00FF00FF,
            c"bm->cells()[2] == static_cast<MarkBit::CellType>(0x00FF00FFu)"
        );
        check!(
            MarkingBitmap::all_bits_set_in_range(
                bm,
                MarkingBitmap::BITS_PER_CELL * 2,
                MarkingBitmap::BITS_PER_CELL * 2 + 8
            ),
            c"bm->AllBitsSetInRange(MarkingBitmap::kBitsPerCell * 2, MarkingBitmap::kBitsPerCell * 2 + 8)"
        );
        check!(
            MarkingBitmap::all_bits_clear_in_range(
                bm,
                MarkingBitmap::BITS_PER_CELL * 2 + 8,
                MarkingBitmap::BITS_PER_CELL * 2 + 16
            ),
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell * 2 + 8, MarkingBitmap::kBitsPerCell * 2 + 16)"
        );
        check!(
            MarkingBitmap::all_bits_set_in_range(
                bm,
                MarkingBitmap::BITS_PER_CELL * 2 + 16,
                MarkingBitmap::BITS_PER_CELL * 2 + 24
            ),
            c"bm->AllBitsSetInRange(MarkingBitmap::kBitsPerCell * 2 + 16, MarkingBitmap::kBitsPerCell * 2 + 24)"
        );
        check!(
            MarkingBitmap::all_bits_clear_in_range(
                bm,
                MarkingBitmap::BITS_PER_CELL * 2 + 24,
                MarkingBitmap::BITS_PER_CELL * 3
            ),
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell * 2 + 24, MarkingBitmap::kBitsPerCell * 3)"
        );
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_multiple_ranges_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestClearMultipleRangesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ClearMultipleRanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrNonAtomicBitmapTestClearMultipleRangesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestClearMultipleRangesTest>>(TestFactoryImplVtable::<NonAtomicBitmapTestClearMultipleRangesTest>::new_non_atomic_bitmap_test_clear_multiple_ranges_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestClearMultipleRangesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // all_bits_set_in_range() and all_bits_clear_in_range() are only used when verifying
        // the heap on the main thread so they don't have atomic implementations.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearMultipleRangesTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestClearMultipleRangesTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestClearMultipleRangesTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestClearMultipleRangesTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestClearMultipleRangesTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestClearMultipleRangesTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestClearMultipleRangesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestClearMultipleRangesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestClearMultipleRangesTestVtable {
        destroy: NonAtomicBitmapTestClearMultipleRangesTest::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestClearMultipleRangesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestClearMultipleRangesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestTransitionMarkBitTest {
    pub base: TestWithMarkingBitmap,
}

impl NonAtomicBitmapTestTransitionMarkBitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let bitmap = TestWithMarkingBitmap::bitmap(this as *mut TestWithMarkingBitmap);
        let locations_size: i32 = 3;
        let mut position: [i32; 3] = [
            (MarkingBitmap::BITS_PER_CELL - 2) as i32,
            (MarkingBitmap::BITS_PER_CELL - 1) as i32,
            MarkingBitmap::BITS_PER_CELL as i32,
        ];
        for i in 0..locations_size {
            let mut mark_bit = MarkingBitmap::mark_bit_from_index_for_testing(
                bitmap,
                *(&raw mut position as *mut i32).offset(i as isize) as u32,
            );
            check!(!mark_bit.get(), c"!mark_bit.template Get<AccessMode::NON_ATOMIC>()");
            check!(MarkBit::set(&raw mut mark_bit), c"mark_bit.template Set<AccessMode::NON_ATOMIC>()");
            check!(mark_bit.get(), c"mark_bit.template Get<AccessMode::NON_ATOMIC>()");
            check!(MarkBit::clear(&raw mut mark_bit), c"mark_bit.Clear()");
            check!(!mark_bit.get(), c"!mark_bit.template Get<AccessMode::NON_ATOMIC>()");
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_transition_mark_bit_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNonAtomicBitmapTestTransitionMarkBitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NonAtomicBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TransitionMarkBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrNonAtomicBitmapTestTransitionMarkBitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NonAtomicBitmapTestTransitionMarkBitTest>>(TestFactoryImplVtable::<NonAtomicBitmapTestTransitionMarkBitTest>::new_non_atomic_bitmap_test_transition_mark_bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NonAtomicBitmapTestTransitionMarkBitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithMarkingBitmap::construct(this as *mut TestWithMarkingBitmap);
        (*this).base.base.vptr =
            &raw const NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithMarkingBitmap::destroy(this as *mut TestWithMarkingBitmap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestTransitionMarkBitTestVtable {
    pub destroy: unsafe fn(*mut NonAtomicBitmapTestTransitionMarkBitTest),
    pub delete: unsafe fn(*mut NonAtomicBitmapTestTransitionMarkBitTest),
    pub set_up: unsafe fn(*mut NonAtomicBitmapTestTransitionMarkBitTest),
    pub tear_down: unsafe fn(*mut NonAtomicBitmapTestTransitionMarkBitTest),
    pub test_body: unsafe fn(*mut NonAtomicBitmapTestTransitionMarkBitTest),
    pub setup: unsafe fn(*mut NonAtomicBitmapTestTransitionMarkBitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<NonAtomicBitmapTestTransitionMarkBitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NonAtomicBitmapTestTransitionMarkBitTestVtable {
        destroy: NonAtomicBitmapTestTransitionMarkBitTest::destroy,
        delete: |p0| unsafe {
            NonAtomicBitmapTestTransitionMarkBitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NonAtomicBitmapTestTransitionMarkBitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
