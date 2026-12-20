// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/active-system-pages-unittest.cc

use crate::lib::memory::{
    UniquePtrActiveSystemPagesTestAddFullBitsetTest, UniquePtrActiveSystemPagesTestAddTest,
    UniquePtrActiveSystemPagesTestAddUnalignedRangeTest, UniquePtrActiveSystemPagesTestClearTest,
    UniquePtrActiveSystemPagesTestReduceFullBitsetTest, UniquePtrActiveSystemPagesTestReduceTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2,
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
pub struct ActiveSystemPagesTestAddTest {
    pub base: Test,
}

impl ActiveSystemPagesTestAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pages.Add(0, 1, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, 1, page_size_bits),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        15,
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
                c"pages.Add(1, 2, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 1, 2, page_size_bits),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        16,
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
                c"pages.Add(63, 64, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 63, 64, page_size_bits),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        17,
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
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{3}".as_ptr(),
                &ActiveSystemPages::size(&raw const pages, page_size_bits),
                &3,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Try to add page a second time.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pages.Add(0, 2, kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, 2, page_size_bits),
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        21,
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
        rt::temp!(t_4, UniquePtrActiveSystemPagesTestAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                12,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                12,
            ),
            UniquePtrActiveSystemPagesTestAddTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ActiveSystemPagesTestAddTest>>(
                    TestFactoryImplVtable::<ActiveSystemPagesTestAddTest>::new_active_system_pages_test_add_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTestAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestAddTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_TEST_VTABLE: rt::Const<(rt::VTable<ActiveSystemPagesTestAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActiveSystemPagesTestAddTestVtable {
            destroy: ActiveSystemPagesTestAddTest::destroy,
            delete: |p0| unsafe {
                ActiveSystemPagesTestAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ActiveSystemPagesTestAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddUnalignedRangeTest {
    pub base: Test,
}

impl ActiveSystemPagesTestAddUnalignedRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let page_size_bits: usize = 12;
        let page_size: usize = 1 << page_size_bits;
        let word_size: usize = 8;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pages.Add(0, kPageSize + kWordSize, kPageSizeBits)".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, page_size + word_size, page_size_bits),
                &2,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        29,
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
                c"pages.Add(3 * kPageSize - kWordSize, 3 * kPageSize, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 3 * page_size - word_size, 3 * page_size, page_size_bits),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        31,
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
                c"pages.Add(kPageSize + kWordSize, 3 * kPageSize - kWordSize, kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::add(
                    &raw mut pages,
                    page_size + word_size,
                    3 * page_size - word_size,
                    page_size_bits,
                ),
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_2!(
            &ActiveSystemPages::size(&raw const pages, page_size_bits),
            &3usize.wrapping_mul(page_size),
            c"pages.Size(kPageSizeBits)",
            c"size_t{3} * kPageSize",
            c"../../test/unittests/heap/base/active-system-pages-unittest.cc"
        );
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_add_unaligned_range_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrActiveSystemPagesTestAddUnalignedRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddUnalignedRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                24,
            ),
            UniquePtrActiveSystemPagesTestAddUnalignedRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ActiveSystemPagesTestAddUnalignedRangeTest>>(TestFactoryImplVtable::<ActiveSystemPagesTestAddUnalignedRangeTest>::new_active_system_pages_test_add_unaligned_range_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTestAddUnalignedRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddUnalignedRangeTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestAddUnalignedRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_UNALIGNED_RANGE_TEST_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTestAddUnalignedRangeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTestAddUnalignedRangeTestVtable {
        destroy: ActiveSystemPagesTestAddUnalignedRangeTest::destroy,
        delete: |p0| unsafe {
            ActiveSystemPagesTestAddUnalignedRangeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ActiveSystemPagesTestAddUnalignedRangeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddFullBitsetTest {
    pub base: Test,
}

impl ActiveSystemPagesTestAddFullBitsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pages.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, 64, page_size_bits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        41,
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
                c"pages.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, 64, page_size_bits),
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        42,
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
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::size(&raw const pages, page_size_bits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_add_full_bitset_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrActiveSystemPagesTestAddFullBitsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddFullBitset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                38,
            ),
            UniquePtrActiveSystemPagesTestAddFullBitsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ActiveSystemPagesTestAddFullBitsetTest>>(TestFactoryImplVtable::<ActiveSystemPagesTestAddFullBitsetTest>::new_active_system_pages_test_add_full_bitset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTestAddFullBitsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestAddFullBitsetTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestAddFullBitsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_ADD_FULL_BITSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTestAddFullBitsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTestAddFullBitsetTestVtable {
        destroy: ActiveSystemPagesTestAddFullBitsetTest::destroy,
        delete: |p0| unsafe {
            ActiveSystemPagesTestAddFullBitsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ActiveSystemPagesTestAddFullBitsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestReduceTest {
    pub base: Test,
}

impl ActiveSystemPagesTestReduceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut original = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"original.Add(0, 3, kPageSizeBits)".as_ptr(),
                c"size_t{3}".as_ptr(),
                &ActiveSystemPages::add(&raw mut original, 0, 3, page_size_bits),
                &3,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut updated = ActiveSystemPages::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"updated.Add(1, 3, kPageSizeBits)".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::add(&raw mut updated, 1, 3, page_size_bits),
                &2,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        52,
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
                c"original.Reduce(updated)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::reduce(&raw mut original, updated),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_reduce_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrActiveSystemPagesTestReduceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Reduce".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrActiveSystemPagesTestReduceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ActiveSystemPagesTestReduceTest>>(
                    TestFactoryImplVtable::<ActiveSystemPagesTestReduceTest>::new_active_system_pages_test_reduce_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTestReduceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestReduceTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestReduceTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestReduceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_TEST_VTABLE: rt::Const<
    (rt::VTable<ActiveSystemPagesTestReduceTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTestReduceTestVtable {
        destroy: ActiveSystemPagesTestReduceTest::destroy,
        delete: |p0| unsafe {
            ActiveSystemPagesTestReduceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ActiveSystemPagesTestReduceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestReduceFullBitsetTest {
    pub base: Test,
}

impl ActiveSystemPagesTestReduceFullBitsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut original = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"original.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::add(&raw mut original, 0, 64, page_size_bits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut updated = ActiveSystemPages::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"updated.Add(63, 64, kPageSizeBits)".as_ptr(),
                c"size_t{1}".as_ptr(),
                &ActiveSystemPages::add(&raw mut updated, 63, 64, page_size_bits),
                &1,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        63,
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
                c"original.Reduce(updated)".as_ptr(),
                c"size_t{63}".as_ptr(),
                &ActiveSystemPages::reduce(&raw mut original, updated),
                &63,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_reduce_full_bitset_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrActiveSystemPagesTestReduceFullBitsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ReduceFullBitset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                57,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                57,
            ),
            UniquePtrActiveSystemPagesTestReduceFullBitsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ActiveSystemPagesTestReduceFullBitsetTest>>(TestFactoryImplVtable::<ActiveSystemPagesTestReduceFullBitsetTest>::new_active_system_pages_test_reduce_full_bitset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTestReduceFullBitsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestReduceFullBitsetTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestReduceFullBitsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_REDUCE_FULL_BITSET_TEST_VTABLE: rt::Const<(
    rt::VTable<ActiveSystemPagesTestReduceFullBitsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ActiveSystemPagesTestReduceFullBitsetTestVtable {
        destroy: ActiveSystemPagesTestReduceFullBitsetTest::destroy,
        delete: |p0| unsafe {
            ActiveSystemPagesTestReduceFullBitsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ActiveSystemPagesTestReduceFullBitsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestClearTest {
    pub base: Test,
}

impl ActiveSystemPagesTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut pages = ActiveSystemPages::new();
        let page_size_bits: usize = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"pages.Add(0, 64, kPageSizeBits)".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, 64, page_size_bits),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        71,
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
                c"pages.Clear()".as_ptr(),
                c"size_t{64}".as_ptr(),
                &ActiveSystemPages::clear(&raw mut pages),
                &64,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        72,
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
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::size(&raw const pages, page_size_bits),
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        73,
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
                c"pages.Add(0, 2, kPageSizeBits)".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::add(&raw mut pages, 0, 2, page_size_bits),
                &2,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        75,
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
                c"pages.Clear()".as_ptr(),
                c"size_t{2}".as_ptr(),
                &ActiveSystemPages::clear(&raw mut pages),
                &2,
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        76,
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
                c"pages.Size(kPageSizeBits)".as_ptr(),
                c"size_t{0}".as_ptr(),
                &ActiveSystemPages::size(&raw const pages, page_size_bits),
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
                        c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_active_system_pages_test_clear_test_test_info() {
    *ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrActiveSystemPagesTestClearTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ActiveSystemPagesTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/base/active-system-pages-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrActiveSystemPagesTestClearTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ActiveSystemPagesTestClearTest>>(
                    TestFactoryImplVtable::<ActiveSystemPagesTestClearTest>::new_active_system_pages_test_clear_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ActiveSystemPagesTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActiveSystemPagesTestClearTestVtable {
    pub destroy: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub delete: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub set_up: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub tear_down: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub test_body: unsafe fn(*mut ActiveSystemPagesTestClearTest),
    pub setup: unsafe fn(*mut ActiveSystemPagesTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ACTIVE_SYSTEM_PAGES_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<ActiveSystemPagesTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ActiveSystemPagesTestClearTestVtable {
            destroy: ActiveSystemPagesTestClearTest::destroy,
            delete: |p0| unsafe {
                ActiveSystemPagesTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ActiveSystemPagesTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
