// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/object-start-bitmap-unittest.cc

use std::ptr;
use crate::include::v8_platform::PageAllocatorPermission;
use crate::lib::memory::{
    UniquePtrObjectStartBitmapTestAdjacentObjectsAtBeginTest, UniquePtrObjectStartBitmapTestAdjacentObjectsAtEndTest,
    UniquePtrObjectStartBitmapTestFindHeaderApproximateTest, UniquePtrObjectStartBitmapTestFindHeaderExactTest,
    UniquePtrObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest,
    UniquePtrObjectStartBitmapTestFindHeaderNextCellTest, UniquePtrObjectStartBitmapTestFindHeaderSameCellTest,
    UniquePtrObjectStartBitmapTestInitialEmptyTest, UniquePtrObjectStartBitmapTestMoreThanZeroEntriesPossibleTest,
    UniquePtrObjectStartBitmapTestSetBitCheckBitTest, UniquePtrObjectStartBitmapTestSetBitClearBitImpliesEmptyTest,
    UniquePtrObjectStartBitmapTestSetBitClearbitCheckBitTest, UniquePtrObjectStartBitmapTestSetBitImpliesNonEmptyTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::globals::{AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_object_start_bitmap_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_false, expect_false_2,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PageWithBitmap {
    pub allocator: PageAllocator,
    pub base: Ptr<rt::c_void>,
    pub bitmap: Ptr<ObjectStartBitmap>,
}

impl PageWithBitmap {
    #[inline]
    pub unsafe fn construct(&self) {
        self.allocator.construct();
        self.m().base =
            self.allocator.allocate_pages(Ptr::null(), PAGE_SIZE, PAGE_SIZE, PageAllocatorPermission::ReadWrite);
        let p = self.base.cast::<ObjectStartBitmap>();
        p.construct();
        self.m().bitmap = p;
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.allocator.free_pages(self.base, PAGE_SIZE);
        self.allocator.destroy();
    }

    #[inline]
    pub unsafe fn bitmap(&self) -> Ptr<ObjectStartBitmap> { self.bitmap }

    #[inline]
    pub unsafe fn base(&self) -> Ptr<rt::c_void> { self.base }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest {
    pub base: Test,
    pub page: PageWithBitmap,
}

rt::derives!(ObjectStartBitmapTest, base: Test);

impl ObjectStartBitmapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_VTABLE));
        self.page.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_VTABLE));
        self.page.destroy();
        Test::destroy(self);
    }

    #[inline]
    pub unsafe fn allocate_object(&self, object_position: usize) {
        self.bitmap().set_bit::<{ AccessMode::NonAtomic as u8 }>(self.object_address(object_position));
    }

    #[inline]
    pub unsafe fn free_object(&self, object_position: usize) {
        self.bitmap().clear_bit::<{ AccessMode::NonAtomic as u8 }>(self.object_address(object_position));
    }

    #[inline]
    pub unsafe fn check_object_allocated(&self, object_position: usize) -> bool {
        self.bitmap().check_bit(self.object_address(object_position))
    }

    #[inline]
    pub unsafe fn object_address(&self, pos: usize) -> Ptr<u8> {
        Ptr::new((self.page.base().raw() as usize).wrapping_add(pos.wrapping_mul(ObjectStartBitmap::granularity()))
            as *mut u8)
    }

    #[inline]
    pub unsafe fn object_header(&self, pos: usize) -> Ptr<HeapObjectHeader> { self.object_address(pos).cast() }

    #[inline]
    pub unsafe fn bitmap(&self) -> Ptr<ObjectStartBitmap> { self.page.bitmap() }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool {
        let mut count: usize = 0;
        self.bitmap().iterate({
            let count = count.p();
            move |_: Ptr<u8>| {
                *count.m() = (*count).wrapping_add(1);
            }
        });
        count == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_VTABLE: rt::Const<(rt::VTable<ObjectStartBitmapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectStartBitmapTestVtable {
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
pub struct ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest {
    pub unsafe fn test_body(&self) {
        let max_entries: usize = 16384;
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_usize_u32(c"0u".p(), c"max_entries".p(), Ptr::to(&mut 0), max_entries.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                    84,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoreThanZeroEntriesPossible".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 82)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 82), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 82), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestMoreThanZeroEntriesPossibleTest>(TestFactoryImpl::<ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest>::new_object_start_bitmap_test_more_than_zero_entries_possible_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_MORE_THAN_ZERO_ENTRIES_POSSIBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestMoreThanZeroEntriesPossibleTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest),
    pub setup:
        unsafe fn(*mut ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_MORE_THAN_ZERO_ENTRIES_POSSIBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestMoreThanZeroEntriesPossibleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestMoreThanZeroEntriesPossibleTestVtable {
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
pub struct ObjectStartBitmapTestInitialEmptyTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestInitialEmptyTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestInitialEmptyTest {
    pub unsafe fn test_body(&self) {
        expect_true_2!(
            self.is_empty(),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"IsEmpty()",
            87
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_initial_empty_test_test_info() {
    *OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"InitialEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 87)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 87), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 87), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestInitialEmptyTest>(TestFactoryImpl::<ObjectStartBitmapTestInitialEmptyTest>::new_object_start_bitmap_test_initial_empty_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestInitialEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestInitialEmptyTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestInitialEmptyTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestInitialEmptyTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestInitialEmptyTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestInitialEmptyTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestInitialEmptyTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestInitialEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestInitialEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestInitialEmptyTestVtable {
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
pub struct ObjectStartBitmapTestSetBitImpliesNonEmptyTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestSetBitImpliesNonEmptyTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestSetBitImpliesNonEmptyTest {
    pub unsafe fn test_body(&self) {
        self.allocate_object(0);
        expect_false_2!(
            self.is_empty(),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"IsEmpty()",
            91
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_implies_non_empty_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetBitImpliesNonEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 89), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestSetBitImpliesNonEmptyTest>(TestFactoryImpl::<ObjectStartBitmapTestSetBitImpliesNonEmptyTest>::new_object_start_bitmap_test_set_bit_implies_non_empty_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestSetBitImpliesNonEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitImpliesNonEmptyTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestSetBitImpliesNonEmptyTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestSetBitImpliesNonEmptyTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestSetBitImpliesNonEmptyTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestSetBitImpliesNonEmptyTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestSetBitImpliesNonEmptyTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestSetBitImpliesNonEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestSetBitImpliesNonEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestSetBitImpliesNonEmptyTestVtable {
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
pub struct ObjectStartBitmapTestSetBitCheckBitTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestSetBitCheckBitTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestSetBitCheckBitTest {
    pub unsafe fn test_body(&self) {
        let object_num: usize = 7;
        self.allocate_object(object_num);
        expect_true_2!(
            self.check_object_allocated(object_num),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"CheckObjectAllocated(object_num)",
            97
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_check_bit_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetBitCheckBit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 94), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestSetBitCheckBitTest>(TestFactoryImpl::<ObjectStartBitmapTestSetBitCheckBitTest>::new_object_start_bitmap_test_set_bit_check_bit_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestSetBitCheckBitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitCheckBitTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestSetBitCheckBitTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestSetBitCheckBitTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestSetBitCheckBitTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestSetBitCheckBitTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestSetBitCheckBitTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestSetBitCheckBitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestSetBitCheckBitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestSetBitCheckBitTestVtable {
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
pub struct ObjectStartBitmapTestSetBitClearbitCheckBitTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestSetBitClearbitCheckBitTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestSetBitClearbitCheckBitTest {
    pub unsafe fn test_body(&self) {
        let object_num: usize = 77;
        self.allocate_object(object_num);
        self.free_object(object_num);
        expect_false_2!(
            self.check_object_allocated(object_num),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"CheckObjectAllocated(object_num)",
            104
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_clearbit_check_bit_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetBitClearbitCheckBit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 100)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 100), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 100), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestSetBitClearbitCheckBitTest>(TestFactoryImpl::<ObjectStartBitmapTestSetBitClearbitCheckBitTest>::new_object_start_bitmap_test_set_bit_clearbit_check_bit_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestSetBitClearbitCheckBitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitClearbitCheckBitTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestSetBitClearbitCheckBitTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestSetBitClearbitCheckBitTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestSetBitClearbitCheckBitTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestSetBitClearbitCheckBitTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestSetBitClearbitCheckBitTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestSetBitClearbitCheckBitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestSetBitClearbitCheckBitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestSetBitClearbitCheckBitTestVtable {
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
pub struct ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest {
    pub unsafe fn test_body(&self) {
        let object_num: usize = 123;
        self.allocate_object(object_num);
        self.free_object(object_num);
        expect_true_2!(
            self.is_empty(),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"IsEmpty()",
            111
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_clear_bit_implies_empty_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetBitClearBitImpliesEmpty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 107), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestSetBitClearBitImpliesEmptyTest>(TestFactoryImpl::<ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest>::new_object_start_bitmap_test_set_bit_clear_bit_implies_empty_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitClearBitImpliesEmptyTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest),
    pub setup:
        unsafe fn(*mut ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestSetBitClearBitImpliesEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestSetBitClearBitImpliesEmptyTestVtable {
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
pub struct ObjectStartBitmapTestAdjacentObjectsAtBeginTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestAdjacentObjectsAtBeginTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestAdjacentObjectsAtBeginTest {
    pub unsafe fn test_body(&self) {
        self.allocate_object(0);
        self.allocate_object(1);
        expect_false!(
            self.check_object_allocated(3),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"CheckObjectAllocated(3)",
            117
        );
        let mut count: usize = 0;
        self.bitmap().iterate({
            let count = count.p();
            move |current: Ptr<u8>| {
                if *count == 0 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"ObjectAddress(0)".p(), c"current".p(), Ptr::to(&mut self.object_address(0)), current.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 121, gtest_ar.failure_message()));
                        t_2.assign(t);
                    }
                } else if *count == 1 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"ObjectAddress(1)".p(), c"current".p(), Ptr::to(&mut self.object_address(1)), current.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 123, gtest_ar.failure_message()));
                        t_2.assign(t);
                    }
                }
                *count.m() = (*count).wrapping_add(1);
            }
        });
        expect_eq_2!(
            Ptr::to(&mut 2),
            count.p(),
            u32,
            usize,
            c"2u",
            c"count",
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            127
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_adjacent_objects_at_begin_test_test_info() {
    *OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AdjacentObjectsAtBegin".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 114), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestAdjacentObjectsAtBeginTest>(TestFactoryImpl::<ObjectStartBitmapTestAdjacentObjectsAtBeginTest>::new_object_start_bitmap_test_adjacent_objects_at_begin_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestAdjacentObjectsAtBeginTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestAdjacentObjectsAtBeginTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestAdjacentObjectsAtBeginTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestAdjacentObjectsAtBeginTestVtable {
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
pub struct ObjectStartBitmapTestAdjacentObjectsAtEndTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestAdjacentObjectsAtEndTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestAdjacentObjectsAtEndTest {
    pub unsafe fn test_body(&self) {
        self.allocate_object(LAST_ENTRY_INDEX);
        self.allocate_object(LAST_ENTRY_INDEX - 1);
        expect_false!(
            self.check_object_allocated(LAST_ENTRY_INDEX - 2),
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            c"CheckObjectAllocated(last_entry_index - 2)",
            135
        );
        let mut count: usize = 0;
        self.bitmap().iterate({
            let count = count.p();
            move |current: Ptr<u8>| {
                if *count == 0 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"ObjectAddress(last_entry_index - 1)".p(), c"current".p(), Ptr::to(&mut self.object_address(LAST_ENTRY_INDEX - 1)), current.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 139, gtest_ar.failure_message()));
                        t_2.assign(t);
                    }
                } else if *count == 1 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u8_ptr_u8(c"ObjectAddress(last_entry_index)".p(), c"current".p(), Ptr::to(&mut self.object_address(LAST_ENTRY_INDEX)), current.p()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 141, gtest_ar.failure_message()));
                        t_2.assign(t);
                    }
                }
                *count.m() = (*count).wrapping_add(1);
            }
        });
        expect_eq_2!(
            Ptr::to(&mut 2),
            count.p(),
            u32,
            usize,
            c"2u",
            c"count",
            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc",
            145
        );
    }
}

pub static OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_adjacent_objects_at_end_test_test_info() {
    *OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"AdjacentObjectsAtEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 130), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestAdjacentObjectsAtEndTest>(TestFactoryImpl::<ObjectStartBitmapTestAdjacentObjectsAtEndTest>::new_object_start_bitmap_test_adjacent_objects_at_end_test())).0).release().cast())
    };
}

pub const LAST_ENTRY_INDEX: usize = ObjectStartBitmap::RESERVED_FOR_BITMAP * ObjectStartBitmap::BITS_PER_CELL - 1;

impl ObjectStartBitmapTestAdjacentObjectsAtEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestAdjacentObjectsAtEndTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtEndTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtEndTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtEndTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtEndTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtEndTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestAdjacentObjectsAtEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestAdjacentObjectsAtEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestAdjacentObjectsAtEndTestVtable {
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
pub struct ObjectStartBitmapTestFindHeaderExactTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestFindHeaderExactTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestFindHeaderExactTest {
    pub unsafe fn test_body(&self) {
        let object_num: usize = 654;
        self.allocate_object(object_num);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"ObjectHeader(object_num)".p(), c"bitmap().FindHeader(ObjectAddress(object_num))".p(), Ptr::to(&mut self.object_header(object_num)), Ptr::to(&mut self.bitmap().find_header::<{ AccessMode::NonAtomic as u8 }>(self.object_address(object_num)))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                    152,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_exact_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindHeaderExact".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 148)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 148), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 148), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestFindHeaderExactTest>(TestFactoryImpl::<ObjectStartBitmapTestFindHeaderExactTest>::new_object_start_bitmap_test_find_header_exact_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestFindHeaderExactTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderExactTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestFindHeaderExactTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestFindHeaderExactTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestFindHeaderExactTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestFindHeaderExactTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestFindHeaderExactTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestFindHeaderExactTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestFindHeaderExactTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderExactTestVtable {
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
pub struct ObjectStartBitmapTestFindHeaderApproximateTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestFindHeaderApproximateTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestFindHeaderApproximateTest {
    pub unsafe fn test_body(&self) {
        let object_num: usize = 654;
        self.allocate_object(object_num);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"ObjectHeader(object_num)".p(), c"bitmap().FindHeader(ObjectAddress(object_num) + kInternalDelta)".p(), Ptr::to(&mut self.object_header(object_num)), Ptr::to(&mut self.bitmap().find_header::<{ AccessMode::NonAtomic as u8 }>(self.object_address(object_num).add(INTERNAL_DELTA)))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                    160,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_approximate_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindHeaderApproximate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 155)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 155), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 155), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestFindHeaderApproximateTest>(TestFactoryImpl::<ObjectStartBitmapTestFindHeaderApproximateTest>::new_object_start_bitmap_test_find_header_approximate_test())).0).release().cast())
    };
}

pub const INTERNAL_DELTA: usize = 37;

impl ObjectStartBitmapTestFindHeaderApproximateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderApproximateTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestFindHeaderApproximateTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestFindHeaderApproximateTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestFindHeaderApproximateTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestFindHeaderApproximateTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestFindHeaderApproximateTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestFindHeaderApproximateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestFindHeaderApproximateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderApproximateTestVtable {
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
pub struct ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest {
    pub unsafe fn test_body(&self) {
        self.allocate_object(0);
        let hint_index = self.object_address(ObjectStartBitmap::max_entries().wrapping_sub(1));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"ObjectHeader(0)".p(), c"bitmap().FindHeader(hint_index)".p(), Ptr::to(&mut self.object_header(0)), Ptr::to(&mut self.bitmap().find_header::<{ AccessMode::NonAtomic as u8 }>(hint_index))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                    166,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_iterating_whole_bitmap_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindHeaderIteratingWholeBitmap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 163), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest>(TestFactoryImpl::<ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest>::new_object_start_bitmap_test_find_header_iterating_whole_bitmap_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest),
    pub setup:
        unsafe fn(*mut ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTestVtable {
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
pub struct ObjectStartBitmapTestFindHeaderNextCellTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestFindHeaderNextCellTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestFindHeaderNextCellTest {
    pub unsafe fn test_body(&self) {
        // This white box test makes use of the fact that cells are of type uint8_t.
        let cell_size: usize = size_of::<u8>();
        self.allocate_object(0);
        self.allocate_object(cell_size - 1);
        let hint = self.object_address(cell_size);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"ObjectHeader(kCellSize - 1)".p(), c"bitmap().FindHeader(hint)".p(), Ptr::to(&mut self.object_header(cell_size - 1)), Ptr::to(&mut self.bitmap().find_header::<{ AccessMode::NonAtomic as u8 }>(hint))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                    175,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_next_cell_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindHeaderNextCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 169)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 169), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 169), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestFindHeaderNextCellTest>(TestFactoryImpl::<ObjectStartBitmapTestFindHeaderNextCellTest>::new_object_start_bitmap_test_find_header_next_cell_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestFindHeaderNextCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderNextCellTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestFindHeaderNextCellTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestFindHeaderNextCellTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestFindHeaderNextCellTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestFindHeaderNextCellTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestFindHeaderNextCellTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestFindHeaderNextCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestFindHeaderNextCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderNextCellTestVtable {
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
pub struct ObjectStartBitmapTestFindHeaderSameCellTest {
    pub base: ObjectStartBitmapTest,
}

rt::derives!(ObjectStartBitmapTestFindHeaderSameCellTest, base: ObjectStartBitmapTest);

impl ObjectStartBitmapTestFindHeaderSameCellTest {
    pub unsafe fn test_body(&self) {
        // This white box test makes use of the fact that cells are of type uint8_t.
        let cell_size: usize = size_of::<u8>();
        self.allocate_object(0);
        self.allocate_object(cell_size - 1);
        let hint = self.object_address(cell_size);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"ObjectHeader(kCellSize - 1)".p(), c"bitmap().FindHeader(hint)".p(), Ptr::to(&mut self.object_header(cell_size - 1)), Ptr::to(&mut self.bitmap().find_header::<{ AccessMode::NonAtomic as u8 }>(hint))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                        184,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<HeapObjectHeader>, Ptr<HeapObjectHeader>, ()>(c"ObjectHeader(kCellSize - 1)".p(), c"bitmap().FindHeader(ObjectAddress(kCellSize - 1))".p(), Ptr::to(&mut self.object_header(cell_size - 1)), Ptr::to(&mut self.bitmap().find_header::<{ AccessMode::NonAtomic as u8 }>(self.object_address(cell_size - 1)))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(),
                    186,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_same_cell_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ObjectStartBitmapTest".p(), rt::zeroed!(allocator<i8>))).0), c"FindHeaderSameCell".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 178)).0), get_type_id_object_start_bitmap_test(), SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 178), SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".p(), 178), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrObjectStartBitmapTestFindHeaderSameCellTest>(TestFactoryImpl::<ObjectStartBitmapTestFindHeaderSameCellTest>::new_object_start_bitmap_test_find_header_same_cell_test())).0).release().cast())
    };
}

impl ObjectStartBitmapTestFindHeaderSameCellTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ObjectStartBitmapTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectStartBitmapTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderSameCellTestVtable {
    pub destroy: unsafe fn(*mut ObjectStartBitmapTestFindHeaderSameCellTest),
    pub delete: unsafe fn(*mut ObjectStartBitmapTestFindHeaderSameCellTest),
    pub set_up: unsafe fn(*mut ObjectStartBitmapTestFindHeaderSameCellTest),
    pub tear_down: unsafe fn(*mut ObjectStartBitmapTestFindHeaderSameCellTest),
    pub test_body: unsafe fn(*mut ObjectStartBitmapTestFindHeaderSameCellTest),
    pub setup: unsafe fn(*mut ObjectStartBitmapTestFindHeaderSameCellTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_VTABLE: rt::Const<(
    rt::VTable<ObjectStartBitmapTestFindHeaderSameCellTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderSameCellTestVtable {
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
