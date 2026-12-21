// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/marking-bitmap-unittest.cc

use std::ptr;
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
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::common::globals::AccessMode;
use crate::src::heap::marking::{
    ClearBitsInCell, ClearCellRangeRelaxed, MarkBit, MarkingBitmap, SetBitsInCell, SetCellRangeRelaxed,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_marking_bitmap;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithMarkingBitmap {
    pub base: Test,
    pub bitmap: MarkingBitmap,
}

rt::derives!(TestWithMarkingBitmap, base: Test);

impl TestWithMarkingBitmap {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_MARKING_BITMAP_VTABLE));
        self.bitmap.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    #[inline]
    pub unsafe fn raw_bitmap(&self) -> Ptr<u8> { self.bitmap().cast() }

    #[inline]
    pub unsafe fn bitmap(&self) -> Ptr<MarkingBitmap> { self.bitmap.p() }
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
        type_info: ptr::null(),
        slots: TestWithMarkingBitmapVtable {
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

rt::derives!(NonAtomicBitmapTestIsZeroInitializedTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestIsZeroInitializedTest {
    pub unsafe fn test_body(&self) {
        // We require all tests to start from a zero-initialized bitmap. Manually
        // verify this invariant here.
        for i in 0..MarkingBitmap::SIZE {
            expect_eq_2!(
                self.raw_bitmap().add(i),
                UNMARKED_BYTE_STATIC.p(),
                u8,
                u8,
                c"raw_bitmap()[i]",
                c"kUnmarkedByte",
                c"../../test/unittests/heap/marking-bitmap-unittest.cc",
                36
            );
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"IsZeroInitialized".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 32)).0), get_type_id_test_with_marking_bitmap(), SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 32), SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 32), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestIsZeroInitializedTest>(TestFactoryImpl::<NonAtomicBitmapTestIsZeroInitializedTest>::new_non_atomic_bitmap_test_is_zero_initialized_test())).0).release().cast())
    };
}

impl NonAtomicBitmapTestIsZeroInitializedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_IS_ZERO_INITIALIZED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestIsZeroInitializedTestVtable {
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
pub struct NonAtomicBitmapTestCellsTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestCellsTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestCellsTest {
    pub unsafe fn test_body(&self) {
        let bm = self.bitmap();
        *bm.cells_mut().add(1).m() = MARKED_CELL;
        let raw = self.raw_bitmap();
        let second_cell_base = MarkingBitmap::BYTES_PER_CELL as i32;
        for i in 0..MarkingBitmap::BYTES_PER_CELL as usize {
            expect_eq_2!(
                raw.add(second_cell_base as usize + i),
                MARKED_BYTE_STATIC.p(),
                u8,
                u8,
                c"raw[second_cell_base + i]",
                c"kMarkedByte",
                c"../../test/unittests/heap/marking-bitmap-unittest.cc",
                46
            );
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CELLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_cells_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CELLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Cells".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    40,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                40,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                40,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestCellsTest>(
                    TestFactoryImpl::<NonAtomicBitmapTestCellsTest>::new_non_atomic_bitmap_test_cells_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NonAtomicBitmapTestCellsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_CELLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
        type_info: ptr::null(),
        slots: NonAtomicBitmapTestCellsTestVtable {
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
pub struct NonAtomicBitmapTestCellsCountTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestCellsCountTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestCellsCountTest {
    pub unsafe fn test_body(&self) {
        let last_cell_index = MarkingBitmap::CELLS_COUNT - 1;
        *self.bitmap().cells_mut().add(last_cell_index).m() = MARKED_CELL;
        // Manually verify on raw memory.
        let raw = self.raw_bitmap();
        for i in 0..MarkingBitmap::SIZE {
            // Last cell should be set.
            if i >= MarkingBitmap::SIZE - MarkingBitmap::BYTES_PER_CELL as usize {
                expect_eq_2!(
                    raw.add(i),
                    MARKED_BYTE_STATIC.p(),
                    u8,
                    u8,
                    c"raw[i]",
                    c"kMarkedByte",
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc",
                    58
                );
            } else {
                expect_eq_2!(
                    raw.add(i),
                    UNMARKED_BYTE_STATIC.p(),
                    u8,
                    u8,
                    c"raw[i]",
                    c"kUnmarkedByte",
                    c"../../test/unittests/heap/marking-bitmap-unittest.cc",
                    60
                );
            }
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_cells_count_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CellsCount".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    50,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                50,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                50,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestCellsCountTest>(
                    TestFactoryImpl::<NonAtomicBitmapTestCellsCountTest>::new_non_atomic_bitmap_test_cells_count_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NonAtomicBitmapTestCellsCountTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_CELLS_COUNT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestCellsCountTestVtable {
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
pub struct NonAtomicBitmapTestIsCleanTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestIsCleanTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestIsCleanTest {
    pub unsafe fn test_body(&self) {
        let bm = self.bitmap();
        expect_true!(bm.is_clean(), c"../../test/unittests/heap/marking-bitmap-unittest.cc", c"bm->IsClean()", 67);
        *bm.cells_mut().add(0).m() = MARKED_CELL;
        expect_false_2!(bm.is_clean(), c"../../test/unittests/heap/marking-bitmap-unittest.cc", c"bm->IsClean()", 69);
    }
}

pub static NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_is_clean_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IsClean".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    65,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                65,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                65,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestIsCleanTest>(
                    TestFactoryImpl::<NonAtomicBitmapTestIsCleanTest>::new_non_atomic_bitmap_test_is_clean_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NonAtomicBitmapTestIsCleanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_IS_CLEAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
        type_info: ptr::null(),
        slots: NonAtomicBitmapTestIsCleanTestVtable {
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

pub unsafe fn clear_test(raw_bitmap: Ptr<u8>, bm: Ptr<MarkingBitmap>) {
    for i in 0..MarkingBitmap::SIZE {
        *raw_bitmap.add(i).m() = 0xFF;
    }
    bm.clear_atomic();
    for i in 0..MarkingBitmap::SIZE {
        expect_eq_2!(
            raw_bitmap.add(i),
            Ptr::to(&mut 0),
            u8,
            i32,
            c"raw_bitmap[i]",
            c"0",
            c"../../test/unittests/heap/marking-bitmap-unittest.cc",
            81
        );
    }
}

pub unsafe fn clear_range1_test<const ACCESS_MODE: i32>(raw_bitmap: Ptr<u8>, bm: Ptr<MarkingBitmap>)
where
    MarkingBitmap: ClearBitsInCell<ACCESS_MODE> + ClearCellRangeRelaxed<ACCESS_MODE>,
{
    *bm.cells_mut().add(0).m() = MARKED_CELL;
    *bm.cells_mut().add(1).m() = MARKED_CELL;
    *bm.cells_mut().add(2).m() = MARKED_CELL;
    bm.clear_range::<ACCESS_MODE>(0, MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2);
    expect_eq!(
        bm.cells_mut().add(0),
        WHITE_CELL_STATIC.p(),
        usize,
        usize,
        c"bm->cells()[0]",
        c"kWhiteCell",
        c"../../test/unittests/heap/marking-bitmap-unittest.cc",
        92
    );
    expect_eq!(
        bm.cells_mut().add(1),
        HIGHER_HALF_MARKED_CELL_STATIC.p(),
        usize,
        usize,
        c"bm->cells()[1]",
        c"kHigherHalfMarkedCell",
        c"../../test/unittests/heap/marking-bitmap-unittest.cc",
        93
    );
    expect_eq_2!(
        bm.cells_mut().add(2),
        MARKED_CELL_STATIC.p(),
        usize,
        usize,
        c"bm->cells()[2]",
        c"kMarkedCell",
        c"../../test/unittests/heap/marking-bitmap-unittest.cc",
        94
    );
}

pub unsafe fn clear_range2_test<const ACCESS_MODE: i32>(raw_bitmap: Ptr<u8>, bm: Ptr<MarkingBitmap>)
where
    MarkingBitmap: ClearBitsInCell<ACCESS_MODE> + ClearCellRangeRelaxed<ACCESS_MODE>,
{
    *bm.cells_mut().add(0).m() = MARKED_CELL;
    *bm.cells_mut().add(1).m() = MARKED_CELL;
    *bm.cells_mut().add(2).m() = MARKED_CELL;
    bm.clear_range::<ACCESS_MODE>(
        MarkingBitmap::BITS_PER_CELL,
        MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2,
    );
    expect_eq!(
        bm.cells_mut().add(0),
        MARKED_CELL_STATIC.p(),
        usize,
        usize,
        c"bm->cells()[0]",
        c"kMarkedCell",
        c"../../test/unittests/heap/marking-bitmap-unittest.cc",
        105
    );
    expect_eq!(
        bm.cells_mut().add(1),
        HIGHER_HALF_MARKED_CELL_STATIC.p(),
        usize,
        usize,
        c"bm->cells()[1]",
        c"kHigherHalfMarkedCell",
        c"../../test/unittests/heap/marking-bitmap-unittest.cc",
        106
    );
    expect_eq_2!(
        bm.cells_mut().add(2),
        MARKED_CELL_STATIC.p(),
        usize,
        usize,
        c"bm->cells()[2]",
        c"kMarkedCell",
        c"../../test/unittests/heap/marking-bitmap-unittest.cc",
        107
    );
}

pub unsafe fn set_and_clear_range_test<const ACCESS_MODE: i32>(raw_bitmap: Ptr<u8>, bm: Ptr<MarkingBitmap>)
where
    MarkingBitmap: SetBitsInCell<ACCESS_MODE>
        + SetCellRangeRelaxed<ACCESS_MODE>
        + ClearBitsInCell<ACCESS_MODE>
        + ClearCellRangeRelaxed<ACCESS_MODE>,
{
    for i in 0..3i32 {
        bm.set_range::<ACCESS_MODE>(i as u32, MarkingBitmap::BITS_PER_CELL + i as u32);
        check_eq!(
            *bm.cells_mut().add(0),
            usize::MAX << i,
            c"bm->cells()[0] == std::numeric_limits<uintptr_t>::max() << i"
        );
        let _cmp = *bm.cells_mut().add(1) == ((1u32 << i) - 1) as usize;
        rt::check!(_cmp, v8_fatal, c"bm->cells()[1] == (1u << i) - 1");
        bm.clear_range::<ACCESS_MODE>(i as u32, MarkingBitmap::BITS_PER_CELL + i as u32);
        check_eq!(*bm.cells_mut().add(0), 0, c"bm->cells()[0] == 0x0u");
        check_eq!(*bm.cells_mut().add(1), 0, c"bm->cells()[1] == 0x0u");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicBitmapTestClearTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(AtomicBitmapTestClearTest, base: TestWithMarkingBitmap);

impl AtomicBitmapTestClearTest {
    pub unsafe fn test_body(&self) { clear_test(self.raw_bitmap(), self.bitmap()); }
}

pub static ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_clear_test_test_info() {
    *ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    124,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                124,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                124,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicBitmapTestClearTest>(
                    TestFactoryImpl::<AtomicBitmapTestClearTest>::new_atomic_bitmap_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicBitmapTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_BITMAP_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
        type_info: ptr::null(),
        slots: AtomicBitmapTestClearTestVtable {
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
pub struct NonAtomicBitmapTestClearTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestClearTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestClearTest {
    pub unsafe fn test_body(&self) { clear_test(self.raw_bitmap(), self.bitmap()); }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    128,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                128,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                128,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestClearTest>(
                    TestFactoryImpl::<NonAtomicBitmapTestClearTest>::new_non_atomic_bitmap_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NonAtomicBitmapTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
        type_info: ptr::null(),
        slots: NonAtomicBitmapTestClearTestVtable {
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
pub struct AtomicBitmapTestClearRange1Test {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(AtomicBitmapTestClearRange1Test, base: TestWithMarkingBitmap);

impl AtomicBitmapTestClearRange1Test {
    pub unsafe fn test_body(&self) {
        clear_range1_test::<{ AccessMode::ATOMIC as i32 }>(self.raw_bitmap(), self.bitmap());
    }
}

pub static ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_clear_range1_test_test_info() {
    *ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearRange1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    132,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                132,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                132,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicBitmapTestClearRange1Test>(
                    TestFactoryImpl::<AtomicBitmapTestClearRange1Test>::new_atomic_bitmap_test_clear_range1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicBitmapTestClearRange1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicBitmapTestClearRange1TestVtable {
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
pub struct NonAtomicBitmapTestClearRange1Test {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestClearRange1Test, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestClearRange1Test {
    pub unsafe fn test_body(&self) {
        clear_range1_test::<{ AccessMode::NON_ATOMIC as i32 }>(self.raw_bitmap(), self.bitmap());
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_range1_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearRange1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    136,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                136,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                136,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestClearRange1Test>(
                    TestFactoryImpl::<NonAtomicBitmapTestClearRange1Test>::new_non_atomic_bitmap_test_clear_range1_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NonAtomicBitmapTestClearRange1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestClearRange1TestVtable {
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
pub struct AtomicBitmapTestClearRange2Test {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(AtomicBitmapTestClearRange2Test, base: TestWithMarkingBitmap);

impl AtomicBitmapTestClearRange2Test {
    pub unsafe fn test_body(&self) {
        clear_range2_test::<{ AccessMode::ATOMIC as i32 }>(self.raw_bitmap(), self.bitmap());
    }
}

pub static ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_clear_range2_test_test_info() {
    *ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearRange2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    140,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                140,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                140,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAtomicBitmapTestClearRange2Test>(
                    TestFactoryImpl::<AtomicBitmapTestClearRange2Test>::new_atomic_bitmap_test_clear_range2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AtomicBitmapTestClearRange2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicBitmapTestClearRange2TestVtable {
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
pub struct NonAtomicBitmapTestClearRange2Test {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestClearRange2Test, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestClearRange2Test {
    pub unsafe fn test_body(&self) {
        clear_range2_test::<{ AccessMode::NON_ATOMIC as i32 }>(self.raw_bitmap(), self.bitmap());
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_range2_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ClearRange2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    144,
                ))
                .0,
            ),
            get_type_id_test_with_marking_bitmap(),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                144,
            ),
            SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(),
                144,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestClearRange2Test>(
                    TestFactoryImpl::<NonAtomicBitmapTestClearRange2Test>::new_non_atomic_bitmap_test_clear_range2_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NonAtomicBitmapTestClearRange2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_CLEAR_RANGE2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestClearRange2TestVtable {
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
pub struct AtomicBitmapTestSetAndClearRangeTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(AtomicBitmapTestSetAndClearRangeTest, base: TestWithMarkingBitmap);

impl AtomicBitmapTestSetAndClearRangeTest {
    pub unsafe fn test_body(&self) {
        set_and_clear_range_test::<{ AccessMode::ATOMIC as i32 }>(self.raw_bitmap(), self.bitmap());
    }
}

pub static ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_atomic_bitmap_test_set_and_clear_range_test_test_info() {
    *ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetAndClearRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 148)).0), get_type_id_test_with_marking_bitmap(), SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 148), SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAtomicBitmapTestSetAndClearRangeTest>(TestFactoryImpl::<AtomicBitmapTestSetAndClearRangeTest>::new_atomic_bitmap_test_set_and_clear_range_test())).0).release().cast())
    };
}

impl AtomicBitmapTestSetAndClearRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: AtomicBitmapTestSetAndClearRangeTestVtable {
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
pub struct NonAtomicBitmapTestSetAndClearRangeTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestSetAndClearRangeTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestSetAndClearRangeTest {
    pub unsafe fn test_body(&self) {
        set_and_clear_range_test::<{ AccessMode::NON_ATOMIC as i32 }>(self.raw_bitmap(), self.bitmap());
    }
}

pub static NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_set_and_clear_range_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetAndClearRange".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 152)).0), get_type_id_test_with_marking_bitmap(), SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 152), SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 152), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestSetAndClearRangeTest>(TestFactoryImpl::<NonAtomicBitmapTestSetAndClearRangeTest>::new_non_atomic_bitmap_test_set_and_clear_range_test())).0).release().cast())
    };
}

impl NonAtomicBitmapTestSetAndClearRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_SET_AND_CLEAR_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestSetAndClearRangeTestVtable {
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

/// all_bits_set_in_range() and all_bits_clear_in_range() are only used when verifying
/// the heap on the main thread so they don't have atomic implementations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonAtomicBitmapTestClearMultipleRangesTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestClearMultipleRangesTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestClearMultipleRangesTest {
    pub unsafe fn test_body(&self) {
        let bm = self.bitmap();
        bm.set_range::<{ AccessMode::NON_ATOMIC as i32 }>(0, MarkingBitmap::BITS_PER_CELL * 3);
        check!(
            bm.all_bits_set_in_range(0, MarkingBitmap::BITS_PER_CELL),
            c"bm->AllBitsSetInRange(0, MarkingBitmap::kBitsPerCell)"
        );
        bm.clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            MarkingBitmap::BITS_PER_CELL / 2,
            MarkingBitmap::BITS_PER_CELL,
        );
        bm.clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            MarkingBitmap::BITS_PER_CELL,
            MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2,
        );
        bm.clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            MarkingBitmap::BITS_PER_CELL * 2 + 8,
            MarkingBitmap::BITS_PER_CELL * 2 + 16,
        );
        bm.clear_range::<{ AccessMode::NON_ATOMIC as i32 }>(
            MarkingBitmap::BITS_PER_CELL * 2 + 24,
            MarkingBitmap::BITS_PER_CELL * 3,
        );
        let _cmp = *bm.cells_mut().add(0) == LOWER_HALF_MARKED_CELL;
        rt::check!(_cmp, v8_fatal, c"bm->cells()[0] == kLowerHalfMarkedCell");
        check!(
            bm.all_bits_set_in_range(0, MarkingBitmap::BITS_PER_CELL / 2),
            c"bm->AllBitsSetInRange(0, MarkingBitmap::kBitsPerCell / 2)"
        );
        check!(
            bm.all_bits_clear_in_range(MarkingBitmap::BITS_PER_CELL / 2, MarkingBitmap::BITS_PER_CELL),
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell)"
        );
        let _cmp = *bm.cells_mut().add(1) == HIGHER_HALF_MARKED_CELL;
        rt::check!(_cmp, v8_fatal, c"bm->cells()[1] == kHigherHalfMarkedCell");
        check!(bm.all_bits_clear_in_range(MarkingBitmap::BITS_PER_CELL, MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2), c"bm->AllBitsClearInRange( MarkingBitmap::kBitsPerCell, MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2)");
        check!(bm.all_bits_set_in_range(MarkingBitmap::BITS_PER_CELL + MarkingBitmap::BITS_PER_CELL / 2, MarkingBitmap::BITS_PER_CELL * 2), c"bm->AllBitsSetInRange( MarkingBitmap::kBitsPerCell + MarkingBitmap::kBitsPerCell / 2, MarkingBitmap::kBitsPerCell * 2)");
        check_eq!(*bm.cells_mut().add(2), 0x00FF00FF, c"bm->cells()[2] == static_cast<MarkBit::CellType>(0x00FF00FFu)");
        check!(
            bm.all_bits_set_in_range(MarkingBitmap::BITS_PER_CELL * 2, MarkingBitmap::BITS_PER_CELL * 2 + 8),
            c"bm->AllBitsSetInRange(MarkingBitmap::kBitsPerCell * 2, MarkingBitmap::kBitsPerCell * 2 + 8)"
        );
        check!(
            bm.all_bits_clear_in_range(MarkingBitmap::BITS_PER_CELL * 2 + 8, MarkingBitmap::BITS_PER_CELL * 2 + 16),
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell * 2 + 8, MarkingBitmap::kBitsPerCell * 2 + 16)"
        );
        check!(
            bm.all_bits_set_in_range(MarkingBitmap::BITS_PER_CELL * 2 + 16, MarkingBitmap::BITS_PER_CELL * 2 + 24),
            c"bm->AllBitsSetInRange(MarkingBitmap::kBitsPerCell * 2 + 16, MarkingBitmap::kBitsPerCell * 2 + 24)"
        );
        check!(
            bm.all_bits_clear_in_range(MarkingBitmap::BITS_PER_CELL * 2 + 24, MarkingBitmap::BITS_PER_CELL * 3),
            c"bm->AllBitsClearInRange(MarkingBitmap::kBitsPerCell * 2 + 24, MarkingBitmap::kBitsPerCell * 3)"
        );
    }
}

pub static NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_clear_multiple_ranges_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClearMultipleRanges".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_test_with_marking_bitmap(), SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 159), SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestClearMultipleRangesTest>(TestFactoryImpl::<NonAtomicBitmapTestClearMultipleRangesTest>::new_non_atomic_bitmap_test_clear_multiple_ranges_test())).0).release().cast())
    };
}

impl NonAtomicBitmapTestClearMultipleRangesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_CLEAR_MULTIPLE_RANGES_TEST_VTABLE));
        // all_bits_set_in_range() and all_bits_clear_in_range() are only used when verifying
        // the heap on the main thread so they don't have atomic implementations.
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestClearMultipleRangesTestVtable {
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
pub struct NonAtomicBitmapTestTransitionMarkBitTest {
    pub base: TestWithMarkingBitmap,
}

rt::derives!(NonAtomicBitmapTestTransitionMarkBitTest, base: TestWithMarkingBitmap);

impl NonAtomicBitmapTestTransitionMarkBitTest {
    pub unsafe fn test_body(&self) {
        let bitmap = self.bitmap();
        let locations_size: i32 = 3;
        let mut position: [i32; 3] = [
            (MarkingBitmap::BITS_PER_CELL - 2) as i32,
            (MarkingBitmap::BITS_PER_CELL - 1) as i32,
            MarkingBitmap::BITS_PER_CELL as i32,
        ];
        for i in 0..locations_size {
            let mut mark_bit =
                bitmap.mark_bit_from_index_for_testing(*position.p().cast::<i32>().offset(i as isize) as u32);
            check!(!mark_bit.get(), c"!mark_bit.template Get<AccessMode::NON_ATOMIC>()");
            check!(MarkBit::set(mark_bit.p().raw()), c"mark_bit.template Set<AccessMode::NON_ATOMIC>()");
            check!(mark_bit.get(), c"mark_bit.template Get<AccessMode::NON_ATOMIC>()");
            check!(mark_bit.clear(), c"mark_bit.Clear()");
            check!(!mark_bit.get(), c"!mark_bit.template Get<AccessMode::NON_ATOMIC>()");
        }
    }
}

pub static NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_non_atomic_bitmap_test_transition_mark_bit_test_test_info() {
    *NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NonAtomicBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"TransitionMarkBit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_test_with_marking_bitmap(), SuiteApiResolver::<TestWithMarkingBitmap>::get_set_up_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 199), SuiteApiResolver::<TestWithMarkingBitmap>::get_tear_down_case_or_suite(c"../../test/unittests/heap/marking-bitmap-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNonAtomicBitmapTestTransitionMarkBitTest>(TestFactoryImpl::<NonAtomicBitmapTestTransitionMarkBitTest>::new_non_atomic_bitmap_test_transition_mark_bit_test())).0).release().cast())
    };
}

impl NonAtomicBitmapTestTransitionMarkBitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithMarkingBitmap::construct(self);
        self.m().vptr = Ptr::new(rt::table!(NON_ATOMIC_BITMAP_TEST_TRANSITION_MARK_BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithMarkingBitmap::destroy(self); }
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
    type_info: ptr::null(),
    slots: NonAtomicBitmapTestTransitionMarkBitTestVtable {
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
