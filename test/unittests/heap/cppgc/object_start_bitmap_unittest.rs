// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/object-start-bitmap-unittest.cc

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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::page_allocator::PageAllocator;
use crate::src::heap::cppgc_internal::globals::{AccessMode, PAGE_SIZE};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_usize_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_object_start_bitmap_test;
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
pub struct PageWithBitmap {
    pub allocator: PageAllocator,
    pub base: *mut rt::c_void,
    pub bitmap: *mut ObjectStartBitmap,
}

impl PageWithBitmap {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        PageAllocator::construct(&raw mut (*this).allocator);
        (*this).base = PageAllocator::allocate_pages(
            &raw mut (*this).allocator,
            std::ptr::null_mut::<rt::c_void>(),
            PAGE_SIZE,
            PAGE_SIZE,
            PageAllocatorPermission::ReadWrite,
        );
        let p = (*this).base as *mut ObjectStartBitmap;
        ObjectStartBitmap::construct(p);
        (*this).bitmap = p;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        PageAllocator::free_pages(&raw mut (*this).allocator, (*this).base, PAGE_SIZE);
        PageAllocator::destroy(&raw mut (*this).allocator);
    }

    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *mut ObjectStartBitmap { (*this).bitmap }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *mut rt::c_void { (*this).base }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTest {
    pub base: Test,
    pub page: PageWithBitmap,
}

impl ObjectStartBitmapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const OBJECT_START_BITMAP_TEST_VTABLE.0.0.slots as *const rt::Table;
        PageWithBitmap::construct(&raw mut (*this).page);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const OBJECT_START_BITMAP_TEST_VTABLE.0.0.slots as *const rt::Table;
        PageWithBitmap::destroy(&raw mut (*this).page);
        Test::destroy(this as *mut Test);
    }

    #[inline]
    pub unsafe fn allocate_object(this: *mut Self, object_position: usize) {
        ObjectStartBitmap::set_bit::<{ AccessMode::NonAtomic as u8 }>(
            Self::bitmap(this),
            Self::object_address(this, object_position),
        );
    }

    #[inline]
    pub unsafe fn free_object(this: *mut Self, object_position: usize) {
        ObjectStartBitmap::clear_bit::<{ AccessMode::NonAtomic as u8 }>(
            Self::bitmap(this),
            Self::object_address(this, object_position),
        );
    }

    #[inline]
    pub unsafe fn check_object_allocated(this: *mut Self, object_position: usize) -> bool {
        ObjectStartBitmap::check_bit(Self::bitmap(this), Self::object_address(this, object_position))
    }

    #[inline]
    pub unsafe fn object_address(this: *const Self, pos: usize) -> *mut u8 {
        (PageWithBitmap::base(&raw const (*this).page) as usize)
            .wrapping_add(pos.wrapping_mul(ObjectStartBitmap::granularity())) as *mut u8
    }

    #[inline]
    pub unsafe fn object_header(this: *const Self, pos: usize) -> *mut HeapObjectHeader {
        Self::object_address(this, pos) as *mut HeapObjectHeader
    }

    #[inline]
    pub unsafe fn bitmap(this: *const Self) -> *mut ObjectStartBitmap {
        PageWithBitmap::bitmap(&raw const (*this).page)
    }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool {
        let mut count: usize = 0;
        ObjectStartBitmap::iterate::<ObjectStartBitmapTestIsEmptyClosure>(
            Self::bitmap(this),
            ObjectStartBitmapTestIsEmptyClosure { count: &raw mut count },
        );
        count == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestIsEmptyClosure {
    pub count: *mut usize,
}

impl ObjectStartBitmapTestIsEmptyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut u8) { *(*this).count = (*(*this).count).wrapping_add(1); }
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
        type_info: std::ptr::null(),
        slots: ObjectStartBitmapTestVtable {
            destroy: ObjectStartBitmapTest::destroy,
            delete: |p0| unsafe {
                ObjectStartBitmapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub trait Call: Sized {
    unsafe fn call(this: *const Self, current: *mut u8);
}

impl Call for ObjectStartBitmapTestIsEmptyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: *mut u8) { ObjectStartBitmapTestIsEmptyClosure::call(this, p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max_entries: usize = 16384;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_usize_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"max_entries".as_ptr(),
                &0,
                &raw const max_entries,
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        84,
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
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestMoreThanZeroEntriesPossibleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoreThanZeroEntriesPossible".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    82,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                82,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                82,
            ),
            UniquePtrObjectStartBitmapTestMoreThanZeroEntriesPossibleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest>::new_object_start_bitmap_test_more_than_zero_entries_possible_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_MORE_THAN_ZERO_ENTRIES_POSSIBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestMoreThanZeroEntriesPossibleTestVtable {
        destroy: ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestMoreThanZeroEntriesPossibleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestInitialEmptyTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestInitialEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::is_empty(
                        this as *const ObjectStartBitmapTest
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEmpty()".as_ptr(),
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
    }
}

pub static OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_initial_empty_test_test_info() {
    *OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestInitialEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InitialEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    87,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                87,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                87,
            ),
            UniquePtrObjectStartBitmapTestInitialEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestInitialEmptyTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestInitialEmptyTest>::new_object_start_bitmap_test_initial_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestInitialEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_INITIAL_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestInitialEmptyTestVtable {
        destroy: ObjectStartBitmapTestInitialEmptyTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestInitialEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestInitialEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitImpliesNonEmptyTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestSetBitImpliesNonEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, 0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::is_empty(
                        this as *const ObjectStartBitmapTest
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        91,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEmpty()".as_ptr(),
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

pub static OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_implies_non_empty_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestSetBitImpliesNonEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetBitImpliesNonEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrObjectStartBitmapTestSetBitImpliesNonEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestSetBitImpliesNonEmptyTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestSetBitImpliesNonEmptyTest>::new_object_start_bitmap_test_set_bit_implies_non_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestSetBitImpliesNonEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_SET_BIT_IMPLIES_NON_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestSetBitImpliesNonEmptyTestVtable {
        destroy: ObjectStartBitmapTestSetBitImpliesNonEmptyTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestSetBitImpliesNonEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestSetBitImpliesNonEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitCheckBitTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestSetBitCheckBitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_num: usize = 7;
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, object_num);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::check_object_allocated(
                        this as *mut ObjectStartBitmapTest,
                        object_num
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(object_num)".as_ptr(),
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
    }
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_check_bit_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestSetBitCheckBitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetBitCheckBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrObjectStartBitmapTestSetBitCheckBitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestSetBitCheckBitTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestSetBitCheckBitTest>::new_object_start_bitmap_test_set_bit_check_bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestSetBitCheckBitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_SET_BIT_CHECK_BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestSetBitCheckBitTestVtable {
        destroy: ObjectStartBitmapTestSetBitCheckBitTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestSetBitCheckBitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestSetBitCheckBitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitClearbitCheckBitTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestSetBitClearbitCheckBitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_num: usize = 77;
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, object_num);
        ObjectStartBitmapTest::free_object(this as *mut ObjectStartBitmapTest, object_num);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::check_object_allocated(
                        this as *mut ObjectStartBitmapTest,
                        object_num
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(object_num)".as_ptr(),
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

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_clearbit_check_bit_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestSetBitClearbitCheckBitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetBitClearbitCheckBit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                100,
            ),
            UniquePtrObjectStartBitmapTestSetBitClearbitCheckBitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestSetBitClearbitCheckBitTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestSetBitClearbitCheckBitTest>::new_object_start_bitmap_test_set_bit_clearbit_check_bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestSetBitClearbitCheckBitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_SET_BIT_CLEARBIT_CHECK_BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestSetBitClearbitCheckBitTestVtable {
        destroy: ObjectStartBitmapTestSetBitClearbitCheckBitTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestSetBitClearbitCheckBitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestSetBitClearbitCheckBitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_num: usize = 123;
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, object_num);
        ObjectStartBitmapTest::free_object(this as *mut ObjectStartBitmapTest, object_num);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::is_empty(
                        this as *const ObjectStartBitmapTest
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsEmpty()".as_ptr(),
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
    }
}

pub static OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_set_bit_clear_bit_implies_empty_test_test_info() {
    *OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestSetBitClearBitImpliesEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetBitClearBitImpliesEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    107,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                107,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                107,
            ),
            UniquePtrObjectStartBitmapTestSetBitClearBitImpliesEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest>::new_object_start_bitmap_test_set_bit_clear_bit_implies_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_SET_BIT_CLEAR_BIT_IMPLIES_EMPTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestSetBitClearBitImpliesEmptyTestVtable {
        destroy: ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestSetBitClearBitImpliesEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestAdjacentObjectsAtBeginTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestAdjacentObjectsAtBeginTest {
    pub unsafe fn test_body(this: *mut Self) {
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, 0);
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::check_object_allocated(
                        this as *mut ObjectStartBitmapTest,
                        3
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(3)".as_ptr(),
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
        let mut count: usize = 0;
        ObjectStartBitmap::iterate::<ObjectStartBitmapTestAdjacentObjectsAtBeginTestTestBodyClosure>(
            ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
            ObjectStartBitmapTestAdjacentObjectsAtBeginTestTestBodyClosure { count: &raw mut count, this_: this },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"2u".as_ptr(), c"count".as_ptr(), &2, &raw const count);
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_adjacent_objects_at_begin_test_test_info() {
    *OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestAdjacentObjectsAtBeginTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AdjacentObjectsAtBegin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrObjectStartBitmapTestAdjacentObjectsAtBeginTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestAdjacentObjectsAtBeginTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestAdjacentObjectsAtBeginTest>::new_object_start_bitmap_test_adjacent_objects_at_begin_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestAdjacentObjectsAtBeginTestTestBodyClosure {
    pub count: *mut usize,
    pub this_: *mut ObjectStartBitmapTestAdjacentObjectsAtBeginTest,
}

impl ObjectStartBitmapTestAdjacentObjectsAtBeginTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, current: *mut u8) {
        if *(*this).count == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u8_ptr_u8(
                    &raw mut gtest_ar,
                    c"ObjectAddress(0)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::object_address((*this).this_ as *const ObjectStartBitmapTest, 0),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            121,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if *(*this).count == 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u8_ptr_u8(
                    &raw mut gtest_ar,
                    c"ObjectAddress(1)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::object_address((*this).this_ as *const ObjectStartBitmapTest, 1),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            123,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        *(*this).count = (*(*this).count).wrapping_add(1);
    }
}

impl ObjectStartBitmapTestAdjacentObjectsAtBeginTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_BEGIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestAdjacentObjectsAtBeginTestVtable {
        destroy: ObjectStartBitmapTestAdjacentObjectsAtBeginTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestAdjacentObjectsAtBeginTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestAdjacentObjectsAtBeginTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for ObjectStartBitmapTestAdjacentObjectsAtBeginTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, current: *mut u8) {
        ObjectStartBitmapTestAdjacentObjectsAtBeginTestTestBodyClosure::call(this, current)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestAdjacentObjectsAtEndTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestAdjacentObjectsAtEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, LAST_ENTRY_INDEX);
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, LAST_ENTRY_INDEX - 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ObjectStartBitmapTest::check_object_allocated(
                        this as *mut ObjectStartBitmapTest,
                        LAST_ENTRY_INDEX - 2
                    )),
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
                            __data: c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            __size: 63,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"CheckObjectAllocated(last_entry_index - 2)".as_ptr(),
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
        let mut count: usize = 0;
        ObjectStartBitmap::iterate::<ObjectStartBitmapTestAdjacentObjectsAtEndTestTestBodyClosure>(
            ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
            ObjectStartBitmapTestAdjacentObjectsAtEndTestTestBodyClosure { count: &raw mut count, this_: this },
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"2u".as_ptr(), c"count".as_ptr(), &2, &raw const count);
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_adjacent_objects_at_end_test_test_info() {
    *OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestAdjacentObjectsAtEndTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AdjacentObjectsAtEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrObjectStartBitmapTestAdjacentObjectsAtEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestAdjacentObjectsAtEndTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestAdjacentObjectsAtEndTest>::new_object_start_bitmap_test_adjacent_objects_at_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const LAST_ENTRY_INDEX: usize = 16383;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestAdjacentObjectsAtEndTestTestBodyClosure {
    pub count: *mut usize,
    pub this_: *mut ObjectStartBitmapTestAdjacentObjectsAtEndTest,
}

impl ObjectStartBitmapTestAdjacentObjectsAtEndTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, current: *mut u8) {
        if *(*this).count == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u8_ptr_u8(
                    &raw mut gtest_ar,
                    c"ObjectAddress(last_entry_index - 1)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::object_address(
                        (*this).this_ as *const ObjectStartBitmapTest,
                        LAST_ENTRY_INDEX - 1,
                    ),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            139,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if *(*this).count == 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u8_ptr_u8(
                    &raw mut gtest_ar,
                    c"ObjectAddress(last_entry_index)".as_ptr(),
                    c"current".as_ptr(),
                    &ObjectStartBitmapTest::object_address(
                        (*this).this_ as *const ObjectStartBitmapTest,
                        LAST_ENTRY_INDEX,
                    ),
                    &raw const current,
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
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            141,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        *(*this).count = (*(*this).count).wrapping_add(1);
    }
}

impl ObjectStartBitmapTestAdjacentObjectsAtEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_ADJACENT_OBJECTS_AT_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestAdjacentObjectsAtEndTestVtable {
        destroy: ObjectStartBitmapTestAdjacentObjectsAtEndTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestAdjacentObjectsAtEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestAdjacentObjectsAtEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for ObjectStartBitmapTestAdjacentObjectsAtEndTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, current: *mut u8) {
        ObjectStartBitmapTestAdjacentObjectsAtEndTestTestBodyClosure::call(this, current)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderExactTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestFindHeaderExactTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_num: usize = 654;
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapObjectHeader, *mut HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(object_num)".as_ptr(),
                c"bitmap().FindHeader(ObjectAddress(object_num))".as_ptr(),
                &ObjectStartBitmapTest::object_header(this as *const ObjectStartBitmapTest, object_num),
                &ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    ObjectStartBitmapTest::object_address(this as *const ObjectStartBitmapTest, object_num),
                ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_exact_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestFindHeaderExactTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindHeaderExact".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    148,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                148,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                148,
            ),
            UniquePtrObjectStartBitmapTestFindHeaderExactTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestFindHeaderExactTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestFindHeaderExactTest>::new_object_start_bitmap_test_find_header_exact_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestFindHeaderExactTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_FIND_HEADER_EXACT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderExactTestVtable {
        destroy: ObjectStartBitmapTestFindHeaderExactTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestFindHeaderExactTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestFindHeaderExactTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderApproximateTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestFindHeaderApproximateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let object_num: usize = 654;
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, object_num);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapObjectHeader, *mut HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(object_num)".as_ptr(),
                c"bitmap().FindHeader(ObjectAddress(object_num) + kInternalDelta)".as_ptr(),
                &ObjectStartBitmapTest::object_header(this as *const ObjectStartBitmapTest, object_num),
                &ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    ObjectStartBitmapTest::object_address(this as *const ObjectStartBitmapTest, object_num)
                        .add(INTERNAL_DELTA),
                ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_approximate_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestFindHeaderApproximateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindHeaderApproximate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrObjectStartBitmapTestFindHeaderApproximateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestFindHeaderApproximateTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestFindHeaderApproximateTest>::new_object_start_bitmap_test_find_header_approximate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const INTERNAL_DELTA: usize = 37;

impl ObjectStartBitmapTestFindHeaderApproximateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_FIND_HEADER_APPROXIMATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderApproximateTestVtable {
        destroy: ObjectStartBitmapTestFindHeaderApproximateTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestFindHeaderApproximateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestFindHeaderApproximateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest {
    pub unsafe fn test_body(this: *mut Self) {
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, 0);
        let hint_index = ObjectStartBitmapTest::object_address(
            this as *const ObjectStartBitmapTest,
            ObjectStartBitmap::max_entries().wrapping_sub(1),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapObjectHeader, *mut HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(0)".as_ptr(),
                c"bitmap().FindHeader(hint_index)".as_ptr(),
                &ObjectStartBitmapTest::object_header(this as *const ObjectStartBitmapTest, 0),
                &ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    hint_index,
                ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_iterating_whole_bitmap_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindHeaderIteratingWholeBitmap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest>::new_object_start_bitmap_test_find_header_iterating_whole_bitmap_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_FIND_HEADER_ITERATING_WHOLE_BITMAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTestVtable {
        destroy: ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestFindHeaderIteratingWholeBitmapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderNextCellTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestFindHeaderNextCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This white box test makes use of the fact that cells are of type uint8_t.
        let cell_size: usize = size_of::<u8>();
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, 0);
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, cell_size - 1);
        let hint = ObjectStartBitmapTest::object_address(this as *const ObjectStartBitmapTest, cell_size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapObjectHeader, *mut HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(kCellSize - 1)".as_ptr(),
                c"bitmap().FindHeader(hint)".as_ptr(),
                &ObjectStartBitmapTest::object_header(this as *const ObjectStartBitmapTest, cell_size - 1),
                &ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    hint,
                ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_next_cell_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestFindHeaderNextCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindHeaderNextCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    169,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                169,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                169,
            ),
            UniquePtrObjectStartBitmapTestFindHeaderNextCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestFindHeaderNextCellTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestFindHeaderNextCellTest>::new_object_start_bitmap_test_find_header_next_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestFindHeaderNextCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_FIND_HEADER_NEXT_CELL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderNextCellTestVtable {
        destroy: ObjectStartBitmapTestFindHeaderNextCellTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestFindHeaderNextCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestFindHeaderNextCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectStartBitmapTestFindHeaderSameCellTest {
    pub base: ObjectStartBitmapTest,
}

impl ObjectStartBitmapTestFindHeaderSameCellTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This white box test makes use of the fact that cells are of type uint8_t.
        let cell_size: usize = size_of::<u8>();
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, 0);
        ObjectStartBitmapTest::allocate_object(this as *mut ObjectStartBitmapTest, cell_size - 1);
        let hint = ObjectStartBitmapTest::object_address(this as *const ObjectStartBitmapTest, cell_size);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapObjectHeader, *mut HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(kCellSize - 1)".as_ptr(),
                c"bitmap().FindHeader(hint)".as_ptr(),
                &ObjectStartBitmapTest::object_header(this as *const ObjectStartBitmapTest, cell_size - 1),
                &ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    hint,
                ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut HeapObjectHeader, *mut HeapObjectHeader>(
                &raw mut gtest_ar,
                c"ObjectHeader(kCellSize - 1)".as_ptr(),
                c"bitmap().FindHeader(ObjectAddress(kCellSize - 1))".as_ptr(),
                &ObjectStartBitmapTest::object_header(this as *const ObjectStartBitmapTest, cell_size - 1),
                &ObjectStartBitmap::find_header::<{ AccessMode::NonAtomic as u8 }>(
                    ObjectStartBitmapTest::bitmap(this as *const ObjectStartBitmapTest),
                    ObjectStartBitmapTest::object_address(this as *const ObjectStartBitmapTest, cell_size - 1),
                ),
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
                        c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_object_start_bitmap_test_find_header_same_cell_test_test_info() {
    *OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrObjectStartBitmapTestFindHeaderSameCellTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ObjectStartBitmapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FindHeaderSameCell".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            get_type_id_object_start_bitmap_test(),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<ObjectStartBitmapTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/object-start-bitmap-unittest.cc".as_ptr(),
                178,
            ),
            UniquePtrObjectStartBitmapTestFindHeaderSameCellTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ObjectStartBitmapTestFindHeaderSameCellTest>>(TestFactoryImplVtable::<ObjectStartBitmapTestFindHeaderSameCellTest>::new_object_start_bitmap_test_find_header_same_cell_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ObjectStartBitmapTestFindHeaderSameCellTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ObjectStartBitmapTest::construct(this as *mut ObjectStartBitmapTest);
        (*this).base.base.vptr =
            &raw const OBJECT_START_BITMAP_TEST_FIND_HEADER_SAME_CELL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectStartBitmapTest::destroy(this as *mut ObjectStartBitmapTest); }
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
    type_info: std::ptr::null(),
    slots: ObjectStartBitmapTestFindHeaderSameCellTestVtable {
        destroy: ObjectStartBitmapTestFindHeaderSameCellTest::destroy,
        delete: |p0| unsafe {
            ObjectStartBitmapTestFindHeaderSameCellTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ObjectStartBitmapTestFindHeaderSameCellTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
