// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/hamt-unittest.cc

use crate::lib::functional::less;
use crate::lib::initializer_list::InitializerListI32Pair;
use crate::lib::map::{MapI32I32PairAllocator, __map_iterator, ne};
use crate::lib::memory::{
    UniquePtrHAMTMismatchedShapesTestIntersectMismatchedShapesTest, UniquePtrHAMTMismatchedShapesTestWithChangesTest,
    UniquePtrHAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest, UniquePtrHAMTTestBasicInsertAndFindTest,
    UniquePtrHAMTTestEmptyStateTest, UniquePtrHAMTTestForceHashCollisionBranchSplitTest,
    UniquePtrHAMTTestForceHashCollisionChainingTest, UniquePtrHAMTTestForceHashCollisionDeepRecursionTest,
    UniquePtrHAMTTestIntersectCollisionsTest, UniquePtrHAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest,
    UniquePtrHAMTTestIntersectDropsNonSharedKeysTest,
    UniquePtrHAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest,
    UniquePtrHAMTTestIntersectWithoutChangesDoesNotAllocateTest, UniquePtrHAMTTestIteratorDeepStructureTest,
    UniquePtrHAMTTestIteratorTraversalTest, UniquePtrHAMTTestLargeInsertionToTriggerBranchingTest,
    UniquePtrHAMTTestMergeIntoIsLeftJoinTest, UniquePtrHAMTTestMergeIntoWithOneChangeIsAPathCopyTest,
    UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateTest,
    UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest, UniquePtrHAMTTestOverwriteValuesTest,
    UniquePtrHAMTTestUpdateInCollisionChainTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{TreeIteratorI32I32ValueType, TreeNodeI32I32};
use crate::lib::utility::pair;
use crate::src::maglev::hamt::{HAMT, HAMTIterator, HAMTNodeType};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_hamt_mismatched_shapes_test, get_type_id_hamt_test,
};
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_ptr_mutrtcvoid, expect_eq_2,
    expect_eq_4,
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
pub struct HAMTTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl HAMTTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const HAMT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    /// Helper to collect all items into a std::map for easy verification
    #[inline]
    pub unsafe fn to_map(ret: *mut MapI32I32PairAllocator, this: *mut Self, hamt: *const HAMT<i32, i32>) {
        MapI32I32PairAllocator::construct(ret);
        let _result = rt::guard(ret);
        {
            let mut it = rt::room!(HAMTIterator<i32, i32>);
            HAMT::<i32, i32>::begin(&raw mut it, *hamt);
            let _it = rt::guard(&raw mut it);
            while {
                rt::temp!(t, HAMTIterator<i32, i32>);
                HAMT::<i32, i32>::end(t.p(), *hamt);
                HAMTIterator::<i32, i32>::ne(&raw const it, t.live())
            } {
                let pair = HAMTIterator::<i32, i32>::deref(&raw const it);
                *MapI32I32PairAllocator::index_5(ret, &raw const pair.first) = pair.second;
                HAMTIterator::<i32, i32>::inc(&raw mut it);
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn insert_with_hash(
        this: *mut Self,
        hamt: *mut HAMT<i32, i32>,
        key: i32,
        value: i32,
        hash: usize,
    ) -> HAMT<i32, i32> {
        HAMT::with_root(HAMT::<i32, i32>::insert_rec(
            hamt,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            (*hamt).root,
            &raw const key,
            &raw const value,
            hash,
            0,
        ))
    }

    #[inline]
    pub unsafe fn find_with_hash(this: *const Self, hamt: HAMT<i32, i32>, key: i32, hash: usize) -> *const i32 {
        hamt.find_helper(hamt.root, &raw const key, hash, 0)
    }

    #[inline]
    pub unsafe fn same_root(this: *const Self, a: HAMT<i32, i32>, b: HAMT<i32, i32>) -> bool { a.root.eq(b.root) }

    #[inline]
    pub unsafe fn is_leaf_root(this: *const Self, a: HAMT<i32, i32>) -> bool {
        !a.root.is_null() && matches!(a.root.type_(), HAMTNodeType::Leaf)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestVtable {
    pub destroy: unsafe fn(*mut HAMTTest),
    pub delete: unsafe fn(*mut HAMTTest),
    pub set_up: unsafe fn(*mut HAMTTest),
    pub tear_down: unsafe fn(*mut HAMTTest),
    pub test_body: unsafe fn(*mut HAMTTest),
    pub setup: unsafe fn(*mut HAMTTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_VTABLE: rt::Const<(rt::VTable<HAMTTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestVtable {
        destroy: HAMTTest::destroy,
        delete: |p0| unsafe {
            HAMTTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestEmptyStateTest {
    pub base: HAMTTest,
}

impl HAMTTestEmptyStateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let hamt = HAMT::<i32, i32>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, HAMTIterator<i32, i32>);
                rt::temp!(t_2, HAMTIterator<i32, i32>);
                EqHelper::compare_2::<HAMTIterator<i32, i32>>(
                    &raw mut gtest_ar,
                    c"hamt.begin()".as_ptr(),
                    c"hamt.end()".as_ptr(),
                    {
                        HAMT::<i32, i32>::begin(t.p(), hamt);
                        t.live()
                    },
                    {
                        HAMT::<i32, i32>::end(t_2.p(), hamt);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"hamt.find(100)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const hamt, &100),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        51,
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
        rt::temp!(t_4, UniquePtrHAMTTestEmptyStateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyState".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrHAMTTestEmptyStateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestEmptyStateTest>>(TestFactoryImplVtable::<
                    HAMTTestEmptyStateTest,
                >::new_hamt_test_empty_state_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestEmptyStateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) = &raw const HAMT_TEST_EMPTY_STATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestEmptyStateTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestEmptyStateTest),
    pub delete: unsafe fn(*mut HAMTTestEmptyStateTest),
    pub set_up: unsafe fn(*mut HAMTTestEmptyStateTest),
    pub tear_down: unsafe fn(*mut HAMTTestEmptyStateTest),
    pub test_body: unsafe fn(*mut HAMTTestEmptyStateTest),
    pub setup: unsafe fn(*mut HAMTTestEmptyStateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_EMPTY_STATE_TEST_VTABLE: rt::Const<(rt::VTable<HAMTTestEmptyStateTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTestEmptyStateTestVtable {
            destroy: HAMTTestEmptyStateTest::destroy,
            delete: |p0| unsafe {
                HAMTTestEmptyStateTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HAMTTestEmptyStateTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestBasicInsertAndFindTest {
    pub base: HAMTTest,
}

impl HAMTTestBasicInsertAndFindTest {
    pub unsafe fn test_body(this: *mut Self) {
        let h0 = HAMT::<i32, i32>::new();
        // Insert first element
        let h1 = HAMT::<i32, i32>::insert(
            &raw const h0,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            100,
        );
        // Verify h1 has it
        let val = HAMT::<i32, i32>::find(&raw const h1, &1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"val".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const val,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        expect_eq_2!(t, val, &100, c"*val", c"100", c"../../test/unittests/maglev/hamt-unittest.cc");
        // Verify h0 is still empty (Persistence/Immutability)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"h0.find(1)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const h0, &1),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Insert second element
        let h2 = HAMT::<i32, i32>::insert(
            &raw const h1,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            200,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*h2.find(1)".as_ptr(),
                c"100".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h2, &1),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*h2.find(2)".as_ptr(),
                c"200".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h2, &2),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify h1 didn't change
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"h1.find(2)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const h1, &2),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_basic_insert_and_find_test_test_info() {
    *HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestBasicInsertAndFindTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BasicInsertAndFind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    54,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                54,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                54,
            ),
            UniquePtrHAMTTestBasicInsertAndFindTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestBasicInsertAndFindTest>>(
                    TestFactoryImplVtable::<HAMTTestBasicInsertAndFindTest>::new_hamt_test_basic_insert_and_find_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestBasicInsertAndFindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestBasicInsertAndFindTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestBasicInsertAndFindTest),
    pub delete: unsafe fn(*mut HAMTTestBasicInsertAndFindTest),
    pub set_up: unsafe fn(*mut HAMTTestBasicInsertAndFindTest),
    pub tear_down: unsafe fn(*mut HAMTTestBasicInsertAndFindTest),
    pub test_body: unsafe fn(*mut HAMTTestBasicInsertAndFindTest),
    pub setup: unsafe fn(*mut HAMTTestBasicInsertAndFindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_VTABLE: rt::Const<(rt::VTable<HAMTTestBasicInsertAndFindTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTestBasicInsertAndFindTestVtable {
            destroy: HAMTTestBasicInsertAndFindTest::destroy,
            delete: |p0| unsafe {
                HAMTTestBasicInsertAndFindTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HAMTTestBasicInsertAndFindTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestOverwriteValuesTest {
    pub base: HAMTTest,
}

impl HAMTTestOverwriteValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h0 = HAMT::<i32, i32>::new();
        h0 = HAMT::<i32, i32>::insert(
            &raw const h0,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            42,
            100,
        );
        // Overwrite key 42 with 999
        let h1 = HAMT::<i32, i32>::insert(
            &raw const h0,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            42,
            999,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*h0.find(42)".as_ptr(),
                c"100".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h0, &42),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*h1.find(42)".as_ptr(),
                c"999".as_ptr(),
                HAMT::<i32, i32>::find(&raw const h1, &42),
                &999,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_OVERWRITE_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_overwrite_values_test_test_info() {
    *HAMT_TEST_OVERWRITE_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestOverwriteValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OverwriteValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrHAMTTestOverwriteValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestOverwriteValuesTest>>(
                    TestFactoryImplVtable::<HAMTTestOverwriteValuesTest>::new_hamt_test_overwrite_values_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestOverwriteValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_OVERWRITE_VALUES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestOverwriteValuesTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestOverwriteValuesTest),
    pub delete: unsafe fn(*mut HAMTTestOverwriteValuesTest),
    pub set_up: unsafe fn(*mut HAMTTestOverwriteValuesTest),
    pub tear_down: unsafe fn(*mut HAMTTestOverwriteValuesTest),
    pub test_body: unsafe fn(*mut HAMTTestOverwriteValuesTest),
    pub setup: unsafe fn(*mut HAMTTestOverwriteValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_OVERWRITE_VALUES_TEST_VTABLE: rt::Const<(rt::VTable<HAMTTestOverwriteValuesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTestOverwriteValuesTestVtable {
            destroy: HAMTTestOverwriteValuesTest::destroy,
            delete: |p0| unsafe {
                HAMTTestOverwriteValuesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HAMTTestOverwriteValuesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestLargeInsertionToTriggerBranchingTest {
    pub base: HAMTTest,
}

impl HAMTTestLargeInsertionToTriggerBranchingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Insert enough items to force creation of Branch nodes and multiple levels.
        // The 5-bit window means 32 items could potentially fill one node,
        // so we go higher to force depth.
        let mut hamt = HAMT::<i32, i32>::new();
        rt::object!(expected = MapI32I32PairAllocator::construct());
        let mut i: i32 = 0;
        while i < 1000 {
            hamt = HAMT::<i32, i32>::insert(
                &raw const hamt,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i.wrapping_mul(2),
            );
            *MapI32I32PairAllocator::index_5(expected, &raw const i) = i.wrapping_mul(2);
            i = i.wrapping_add(1);
        }
        // Verify all items are present
        let mut begin = MapI32I32PairAllocator::begin_2(expected);
        let end = MapI32I32PairAllocator::end_2(expected);
        while ne::<i32, i32, TreeNodeI32I32>(begin, end) {
            let kv = __map_iterator::<TreeIteratorI32I32ValueType>::deref(&raw const begin) as *const pair<i32, i32>;
            let val = HAMT::<i32, i32>::find(&raw const hamt, &raw const (*kv).first);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                    &raw mut gtest_ar,
                    c"val".as_ptr(),
                    c"nullptr".as_ptr(),
                    &raw const val,
                    &std::ptr::null_mut::<rt::c_void>(),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = Message::shl::<i32>(
                            Message::shl_i8_array::<20>(t.live(), rt::literal(b"Failed to find key \0")),
                            (*kv).first,
                        ) as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            104,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"*val".as_ptr(),
                    c"kv.second".as_ptr(),
                    val,
                    &raw const (*kv).second,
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
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            105,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            __map_iterator::<TreeIteratorI32I32ValueType>::inc(&raw mut begin);
        }
        // Verify Iterator covers everything
        let mut actual = rt::room!(MapI32I32PairAllocator);
        HAMTTest::to_map(&raw mut actual, this as *mut HAMTTest, &raw const hamt);
        let _actual = rt::guard(&raw mut actual);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"actual".as_ptr(),
                expected,
                &raw const actual,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_large_insertion_to_trigger_branching_test_test_info() {
    *HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestLargeInsertionToTriggerBranchingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LargeInsertionToTriggerBranching".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrHAMTTestLargeInsertionToTriggerBranchingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestLargeInsertionToTriggerBranchingTest>>(TestFactoryImplVtable::<HAMTTestLargeInsertionToTriggerBranchingTest>::new_hamt_test_large_insertion_to_trigger_branching_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestLargeInsertionToTriggerBranchingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestLargeInsertionToTriggerBranchingTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestLargeInsertionToTriggerBranchingTest),
    pub delete: unsafe fn(*mut HAMTTestLargeInsertionToTriggerBranchingTest),
    pub set_up: unsafe fn(*mut HAMTTestLargeInsertionToTriggerBranchingTest),
    pub tear_down: unsafe fn(*mut HAMTTestLargeInsertionToTriggerBranchingTest),
    pub test_body: unsafe fn(*mut HAMTTestLargeInsertionToTriggerBranchingTest),
    pub setup: unsafe fn(*mut HAMTTestLargeInsertionToTriggerBranchingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestLargeInsertionToTriggerBranchingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestLargeInsertionToTriggerBranchingTestVtable {
        destroy: HAMTTestLargeInsertionToTriggerBranchingTest::destroy,
        delete: |p0| unsafe {
            HAMTTestLargeInsertionToTriggerBranchingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestLargeInsertionToTriggerBranchingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestForceHashCollisionChainingTest {
    pub base: HAMTTest,
}

impl HAMTTestForceHashCollisionChainingTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Scenario: Two different keys have the EXACT same hash.
        // Expectation: They should live in the same Leaf node via the 'next' pointer.
        // We don't have access to internal Node pointers easily, but we verify
        // that both keys are retrievable despite the collision.

        let mut hamt = HAMT::<i32, i32>::new();
        let fixed_hash: usize = 0xDEADBEEF;
        // Insert Key 1
        hamt = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut hamt, 1, 10, fixed_hash);
        // Insert Key 2 with SAME hash
        hamt = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut hamt, 2, 20, fixed_hash);
        // Verify both exist
        let v1 = HAMTTest::find_with_hash(this as *const HAMTTest, hamt, 1, fixed_hash);
        let v2 = HAMTTest::find_with_hash(this as *const HAMTTest, hamt, 2, fixed_hash);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"v1".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const v1,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"v2".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const v2,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"*v1".as_ptr(), c"10".as_ptr(), v1, &10);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"*v2".as_ptr(), c"20".as_ptr(), v2, &20);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify non-existent key with same hash returns null
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(hamt, 3, kFixedHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, hamt, 3, fixed_hash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_force_hash_collision_chaining_test_test_info() {
    *HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestForceHashCollisionChainingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForceHashCollision_Chaining".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    113,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrHAMTTestForceHashCollisionChainingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestForceHashCollisionChainingTest>>(TestFactoryImplVtable::<HAMTTestForceHashCollisionChainingTest>::new_hamt_test_force_hash_collision_chaining_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestForceHashCollisionChainingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestForceHashCollisionChainingTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestForceHashCollisionChainingTest),
    pub delete: unsafe fn(*mut HAMTTestForceHashCollisionChainingTest),
    pub set_up: unsafe fn(*mut HAMTTestForceHashCollisionChainingTest),
    pub tear_down: unsafe fn(*mut HAMTTestForceHashCollisionChainingTest),
    pub test_body: unsafe fn(*mut HAMTTestForceHashCollisionChainingTest),
    pub setup: unsafe fn(*mut HAMTTestForceHashCollisionChainingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestForceHashCollisionChainingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestForceHashCollisionChainingTestVtable {
        destroy: HAMTTestForceHashCollisionChainingTest::destroy,
        delete: |p0| unsafe {
            HAMTTestForceHashCollisionChainingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestForceHashCollisionChainingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestForceHashCollisionBranchSplitTest {
    pub base: HAMTTest,
}

impl HAMTTestForceHashCollisionBranchSplitTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Scenario: Two keys collide on the first 5 bits (Level 0),
        // but differ on the next 5 bits (Level 1).
        // Expectation: The HAMT should grow a new Branch node at Level 1.

        let mut hamt = HAMT::<i32, i32>::new();
        // Hash A: ...00000 00000 (0)
        let hash_a: usize = 0;
        // Hash B: ...00001 00000 (32)
        // Level 0 (bits 0-4): 0 (Same as hashA -> Collision)
        // Level 1 (bits 5-9): 1 (Different -> Split)
        let hash_b = (1i32 << 5) as usize;
        hamt = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut hamt, 1, 10, hash_a);
        hamt = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut hamt, 2, 20, hash_b);
        // Both should be found
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(hamt, 1, hashA)".as_ptr(),
                c"10".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, hamt, 1, hash_a),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(hamt, 2, hashB)".as_ptr(),
                c"20".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, hamt, 2, hash_b),
                &20,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_force_hash_collision_branch_split_test_test_info() {
    *HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestForceHashCollisionBranchSplitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForceHashCollision_BranchSplit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrHAMTTestForceHashCollisionBranchSplitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestForceHashCollisionBranchSplitTest>>(TestFactoryImplVtable::<HAMTTestForceHashCollisionBranchSplitTest>::new_hamt_test_force_hash_collision_branch_split_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestForceHashCollisionBranchSplitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestForceHashCollisionBranchSplitTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestForceHashCollisionBranchSplitTest),
    pub delete: unsafe fn(*mut HAMTTestForceHashCollisionBranchSplitTest),
    pub set_up: unsafe fn(*mut HAMTTestForceHashCollisionBranchSplitTest),
    pub tear_down: unsafe fn(*mut HAMTTestForceHashCollisionBranchSplitTest),
    pub test_body: unsafe fn(*mut HAMTTestForceHashCollisionBranchSplitTest),
    pub setup: unsafe fn(*mut HAMTTestForceHashCollisionBranchSplitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestForceHashCollisionBranchSplitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestForceHashCollisionBranchSplitTestVtable {
        destroy: HAMTTestForceHashCollisionBranchSplitTest::destroy,
        delete: |p0| unsafe {
            HAMTTestForceHashCollisionBranchSplitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestForceHashCollisionBranchSplitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestForceHashCollisionDeepRecursionTest {
    pub base: HAMTTest,
}

impl HAMTTestForceHashCollisionDeepRecursionTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Scenario: Force a collision that persists for several levels
        // to ensure the recursive insert_rec logic works.

        let mut h0 = HAMT::<i32, i32>::new();
        // Both hashes are 0 for the first 10 bits (Level 0 and Level 1).
        // They diverge at Level 2 (bits 10-14).
        let hash_a: usize = 0;
        let hash_b = (1i32 << 10) as usize; // 1024
        let mut h1 = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h0, 1, 100, hash_a);
        let h2 = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h1, 2, 200, hash_b);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(h0, 1, hashA)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, h0, 1, hash_a),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(h0, 2, hashB)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, h0, 2, hash_b),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 1, hashA)".as_ptr(),
                c"100".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, h1, 1, hash_a),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(h1, 2, hashB)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, h1, 2, hash_b),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(h2, 1, hashA)".as_ptr(),
                c"100".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, h2, 1, hash_a),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_4!(
            a,
            HAMTTest::find_with_hash(this as *const HAMTTest, h2, 2, hash_b),
            &200,
            c"*FindWithHash(h2, 2, hashB)",
            c"200",
            c"../../test/unittests/maglev/hamt-unittest.cc"
        );
    }
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_force_hash_collision_deep_recursion_test_test_info() {
    *HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestForceHashCollisionDeepRecursionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ForceHashCollision_DeepRecursion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                164,
            ),
            UniquePtrHAMTTestForceHashCollisionDeepRecursionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestForceHashCollisionDeepRecursionTest>>(TestFactoryImplVtable::<HAMTTestForceHashCollisionDeepRecursionTest>::new_hamt_test_force_hash_collision_deep_recursion_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestForceHashCollisionDeepRecursionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestForceHashCollisionDeepRecursionTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestForceHashCollisionDeepRecursionTest),
    pub delete: unsafe fn(*mut HAMTTestForceHashCollisionDeepRecursionTest),
    pub set_up: unsafe fn(*mut HAMTTestForceHashCollisionDeepRecursionTest),
    pub tear_down: unsafe fn(*mut HAMTTestForceHashCollisionDeepRecursionTest),
    pub test_body: unsafe fn(*mut HAMTTestForceHashCollisionDeepRecursionTest),
    pub setup: unsafe fn(*mut HAMTTestForceHashCollisionDeepRecursionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestForceHashCollisionDeepRecursionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestForceHashCollisionDeepRecursionTestVtable {
        destroy: HAMTTestForceHashCollisionDeepRecursionTest::destroy,
        delete: |p0| unsafe {
            HAMTTestForceHashCollisionDeepRecursionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestForceHashCollisionDeepRecursionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestUpdateInCollisionChainTest {
    pub base: HAMTTest,
}

impl HAMTTestUpdateInCollisionChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Scenario: We have a linked list of collisions. We update one of them.
        // This verifies that `insert_in_collision_list_rec` handles immutable updates
        // correctly (copying the path down the linked list).

        let mut h0 = HAMT::<i32, i32>::new();
        let hash: usize = 0x555;
        // Create chain: [Key1] -> [Key2] -> [Key3]
        h0 = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h0, 1, 10, hash);
        h0 = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h0, 2, 20, hash);
        h0 = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h0, 3, 30, hash);
        // Update Key 2 (middle of chain)
        let h1 = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h0, 2, 222, hash);
        // Verify h1 (New Tree)
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 1, kHash)".as_ptr(),
                c"10".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, h1, 1, hash),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 2, kHash)".as_ptr(),
                c"222".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, h1, 2, hash),
                &222,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(h1, 3, kHash)".as_ptr(),
                c"30".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, h1, 3, hash),
                &30,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify h0 (Old Tree) - Persistence Check
        let old_val = HAMTTest::find_with_hash(this as *const HAMTTest, h0, 2, hash);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"old_val".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const old_val,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        211,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"*old_val".as_ptr(), c"20".as_ptr(), old_val, &20);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_update_in_collision_chain_test_test_info() {
    *HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestUpdateInCollisionChainTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"UpdateInCollisionChain".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrHAMTTestUpdateInCollisionChainTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestUpdateInCollisionChainTest>>(TestFactoryImplVtable::<HAMTTestUpdateInCollisionChainTest>::new_hamt_test_update_in_collision_chain_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestUpdateInCollisionChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestUpdateInCollisionChainTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestUpdateInCollisionChainTest),
    pub delete: unsafe fn(*mut HAMTTestUpdateInCollisionChainTest),
    pub set_up: unsafe fn(*mut HAMTTestUpdateInCollisionChainTest),
    pub tear_down: unsafe fn(*mut HAMTTestUpdateInCollisionChainTest),
    pub test_body: unsafe fn(*mut HAMTTestUpdateInCollisionChainTest),
    pub setup: unsafe fn(*mut HAMTTestUpdateInCollisionChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestUpdateInCollisionChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestUpdateInCollisionChainTestVtable {
        destroy: HAMTTestUpdateInCollisionChainTest::destroy,
        delete: |p0| unsafe {
            HAMTTestUpdateInCollisionChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestUpdateInCollisionChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoIsLeftJoinTest {
    pub base: HAMTTest,
}

impl HAMTTestMergeIntoIsLeftJoinTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Left Join (Keep all from A, update from B).

        let mut h_a = HAMT::<i32, i32>::new();
        h_a = HAMT::<i32, i32>::insert(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            10,
        );
        h_a = HAMT::<i32, i32>::insert(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            20,
        );
        let mut h_b = HAMT::<i32, i32>::new();
        h_b = HAMT::<i32, i32>::insert(
            &raw const h_b,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            200,
        );
        h_b = HAMT::<i32, i32>::insert(
            &raw const h_b,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            3,
            300,
        );
        let mut summer = HAMTTestMergeIntoIsLeftJoinTestTestBodyClosure { _empty: 0 };
        // Perform merge: Result = A merge B
        let result = HAMT::<i32, i32>::merge_into::<*mut HAMTTestMergeIntoIsLeftJoinTestTestBodyClosure>(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_b,
            &raw mut summer,
        );
        // 1 was in A, not B. Should remain 10.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"result.find(1)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &1),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        232,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*result.find(1)".as_ptr(),
                c"10".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result, &1),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 2 was in both. Should be 20 + 200 = 220.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"result.find(2)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &2),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*result.find(2)".as_ptr(),
                c"220".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result, &2),
                &220,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // 3 was in B only. Since implementation iterates mapA (LHS),
        // it should NOT be in the result.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"result.find(3)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &3),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_is_left_join_test_test_info() {
    *HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestMergeIntoIsLeftJoinTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeIntoIsLeftJoin".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    215,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                215,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                215,
            ),
            UniquePtrHAMTTestMergeIntoIsLeftJoinTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestMergeIntoIsLeftJoinTest>>(TestFactoryImplVtable::<HAMTTestMergeIntoIsLeftJoinTest>::new_hamt_test_merge_into_is_left_join_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoIsLeftJoinTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestMergeIntoIsLeftJoinTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.wrapping_add(b) }
}

impl HAMTTestMergeIntoIsLeftJoinTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoIsLeftJoinTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestMergeIntoIsLeftJoinTest),
    pub delete: unsafe fn(*mut HAMTTestMergeIntoIsLeftJoinTest),
    pub set_up: unsafe fn(*mut HAMTTestMergeIntoIsLeftJoinTest),
    pub tear_down: unsafe fn(*mut HAMTTestMergeIntoIsLeftJoinTest),
    pub test_body: unsafe fn(*mut HAMTTestMergeIntoIsLeftJoinTest),
    pub setup: unsafe fn(*mut HAMTTestMergeIntoIsLeftJoinTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestMergeIntoIsLeftJoinTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestMergeIntoIsLeftJoinTestVtable {
        destroy: HAMTTestMergeIntoIsLeftJoinTest::destroy,
        delete: |p0| unsafe {
            HAMTTestMergeIntoIsLeftJoinTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestMergeIntoIsLeftJoinTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub trait Call: Sized {
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32;
}

impl Call for HAMTTestMergeIntoIsLeftJoinTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestMergeIntoIsLeftJoinTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest {
    pub base: HAMTTest,
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_a = HAMT::<i32, i32>::insert(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i,
            );
            // {hB} holds smaller values, so a max-merge into {hA} changes nothing.
            h_b = HAMT::<i32, i32>::insert(
                &raw const h_b,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i - 1,
            );
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut max = HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestTestBodyClosure { _empty: 0 };
        let result =
            HAMT::<i32, i32>::merge_into::<*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestTestBodyClosure>(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                h_b,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        h_a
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                rt::temp!(t_2, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"ToMap(hA)".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        HAMTTest::to_map(t_2.p(), this as *mut HAMTTest, &raw const h_a);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_without_changes_does_not_allocate_test_test_info() {
    *HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeIntoWithoutChangesDoesNotAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest>>(TestFactoryImplVtable::<HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest>::new_hamt_test_merge_into_without_changes_does_not_allocate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest),
    pub delete: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest),
    pub set_up: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest),
    pub tear_down: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest),
    pub test_body: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest),
    pub setup: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestVtable {
        destroy: HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest::destroy,
        delete: |p0| unsafe {
            HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest {
    pub base: HAMTTest,
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        // Same hash for every key, so everything ends up in one collision chain.
        for i in 0..10i32 {
            h_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_a, i, i, 0x1234);
            h_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_b, i, i - 1, 0x1234);
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut max = HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestTestBodyClosure { _empty: 0 };
        let result = HAMT::<i32, i32>::merge_into::<
            *mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestTestBodyClosure,
        >(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_b,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        275,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        h_a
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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

pub static HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_without_changes_does_not_allocate_with_collisions_test_test_info() {
    *HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeIntoWithoutChangesDoesNotAllocateWithCollisions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                262,
            ),
            UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest>>(TestFactoryImplVtable::<HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest>::new_hamt_test_merge_into_without_changes_does_not_allocate_with_collisions_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest),
    pub delete: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest),
    pub set_up: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest),
    pub tear_down: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest),
    pub test_body: unsafe fn(*mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest),
    pub setup: unsafe fn(
        *mut HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestVtable {
        destroy: HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest::destroy,
        delete: |p0| unsafe {
            HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithOneChangeIsAPathCopyTest {
    pub base: HAMTTest,
}

impl HAMTTestMergeIntoWithOneChangeIsAPathCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_a = HAMT::<i32, i32>::insert(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i,
            );
            h_b = HAMT::<i32, i32>::insert(
                &raw const h_b,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i - 1,
            );
        }
        // A single key now wins the merge.
        h_b = HAMT::<i32, i32>::insert(
            &raw const h_b,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            42,
            4242,
        );
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut max = HAMTTestMergeIntoWithOneChangeIsAPathCopyTestTestBodyClosure { _empty: 0 };
        let result = HAMT::<i32, i32>::merge_into::<*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTestTestBodyClosure>(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_b,
            &raw mut max,
        );
        let allocated = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ))
        .wrapping_sub(allocated_before);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        h_a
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"result.find(42)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result, &42),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        295,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*result.find(42)".as_ptr(),
                c"4242".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result, &42),
                &4242,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i: i32 = 0;
        while i < 200 {
            'next: {
                if i == 42 {
                    break 'next;
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                        &raw mut gtest_ar,
                        c"result.find(i)".as_ptr(),
                        c"nullptr".as_ptr(),
                        &HAMT::<i32, i32>::find(&raw const result, &raw const i),
                        &std::ptr::null_mut::<rt::c_void>(),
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
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                299,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"*result.find(i)".as_ptr(),
                        c"i".as_ptr(),
                        HAMT::<i32, i32>::find(&raw const result, &raw const i),
                        &raw const i,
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
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                300,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        // Only the path to the changed key is rebuilt, not the whole map. The bound
        // is deliberately loose; the point is that it does not scale with the size
        // of the map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_u32_usize(
                &raw mut gtest_ar,
                c"allocated".as_ptr(),
                c"1024u".as_ptr(),
                &raw const allocated,
                &1024,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_with_one_change_is_a_path_copy_test_test_info() {
    *HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestMergeIntoWithOneChangeIsAPathCopyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MergeIntoWithOneChangeIsAPathCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    279,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                279,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                279,
            ),
            UniquePtrHAMTTestMergeIntoWithOneChangeIsAPathCopyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestMergeIntoWithOneChangeIsAPathCopyTest>>(TestFactoryImplVtable::<HAMTTestMergeIntoWithOneChangeIsAPathCopyTest>::new_hamt_test_merge_into_with_one_change_is_a_path_copy_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithOneChangeIsAPathCopyTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestMergeIntoWithOneChangeIsAPathCopyTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestMergeIntoWithOneChangeIsAPathCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestMergeIntoWithOneChangeIsAPathCopyTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTest),
    pub delete: unsafe fn(*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTest),
    pub set_up: unsafe fn(*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTest),
    pub tear_down: unsafe fn(*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTest),
    pub test_body: unsafe fn(*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTest),
    pub setup: unsafe fn(*mut HAMTTestMergeIntoWithOneChangeIsAPathCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestMergeIntoWithOneChangeIsAPathCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestMergeIntoWithOneChangeIsAPathCopyTestVtable {
        destroy: HAMTTestMergeIntoWithOneChangeIsAPathCopyTest::destroy,
        delete: |p0| unsafe {
            HAMTTestMergeIntoWithOneChangeIsAPathCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestMergeIntoWithOneChangeIsAPathCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestMergeIntoWithOneChangeIsAPathCopyTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestMergeIntoWithOneChangeIsAPathCopyTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTest {
    pub base: HAMTTest,
}

impl HAMTMismatchedShapesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) = &raw const HAMT_MISMATCHED_SHAPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }

    /// Hashes are picked so that key 1 is a lone leaf in {small} but shares a
    /// level-1 branch with key 3 in {big}:
    ///   0x01: level 0 bit 1, level 1 bit 0
    ///   0x21: level 0 bit 1, level 1 bit 1
    ///   0x02: level 0 bit 2
    ///
    ///   small: root{1: Leaf(1), 2: Leaf(2)}
    ///   big:   root{1: Branch{0: Leaf(1), 1: Leaf(3)}, 2: Leaf(2)}
    pub const HASH1: usize = 1;

    pub const HASH2: usize = 2;

    pub const HASH3: usize = 0x21;

    #[inline]
    pub unsafe fn make_small(this: *mut Self, v1: i32, v2: i32) -> HAMT<i32, i32> {
        let mut h = HAMT::<i32, i32>::new();
        h = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h, 1, v1, Self::HASH1);
        HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h, 2, v2, Self::HASH2)
    }

    #[inline]
    pub unsafe fn make_big(this: *mut Self, v1: i32, v2: i32, v3: i32) -> HAMT<i32, i32> {
        let mut h = HAMT::<i32, i32>::new();
        h = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h, 1, v1, Self::HASH1);
        h = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h, 3, v3, Self::HASH3);
        HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h, 2, v2, Self::HASH2)
    }

    #[inline]
    pub unsafe fn max(a: i32, b: i32) -> i32 { a.max(b) }

    #[inline]
    pub unsafe fn min(a: i32, b: i32) -> i32 { a.min(b) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestVtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub set_up: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub tear_down: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub test_body: unsafe fn(*mut HAMTMismatchedShapesTest),
    pub setup: unsafe fn(*mut HAMTMismatchedShapesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_MISMATCHED_SHAPES_TEST_VTABLE: rt::Const<(rt::VTable<HAMTMismatchedShapesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTMismatchedShapesTestVtable {
            destroy: HAMTMismatchedShapesTest::destroy,
            delete: |p0| unsafe {
                HAMTMismatchedShapesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest {
    pub base: HAMTMismatchedShapesTest,
}

impl HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let small = HAMTMismatchedShapesTest::make_small(this as *mut HAMTMismatchedShapesTest, 10, 20);
        let big = HAMTMismatchedShapesTest::make_big(this as *mut HAMTMismatchedShapesTest, 5, 5, 5);
        // Leaf(1) x Branch{1, 3}: MergeIntoLeaf.
        let mut allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut result = HAMT::<i32, i32>::merge_into::<Option<unsafe fn(i32, i32) -> i32>>(
            &raw const small,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            big,
            Some(HAMTMismatchedShapesTest::max),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        small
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        346,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, small)".as_ptr(),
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
        // Branch{1, 3} x Leaf(1): merge_into_branch.
        allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        result = HAMT::<i32, i32>::merge_into::<Option<unsafe fn(i32, i32) -> i32>>(
            &raw const big,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            small,
            Some(HAMTMismatchedShapesTest::min),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        big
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        352,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, big)".as_ptr(),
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

pub static HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_mismatched_shapes_test_without_changes_does_not_allocate_test_test_info() {
    *HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTMismatchedShapesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WithoutChangesDoesNotAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    338,
                );
                t_2.live()
            },
            get_type_id_hamt_mismatched_shapes_test(),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                338,
            ),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                338,
            ),
            UniquePtrHAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest>,
                >(TestFactoryImplVtable::<
                    HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest,
                >::new_hamt_mismatched_shapes_test_without_changes_does_not_allocate_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTMismatchedShapesTest::construct(this as *mut HAMTMismatchedShapesTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTMismatchedShapesTest::destroy(this as *mut HAMTMismatchedShapesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTestVtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest),
    pub set_up: unsafe fn(*mut HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest),
    pub tear_down: unsafe fn(*mut HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest),
    pub test_body: unsafe fn(*mut HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest),
    pub setup:
        unsafe fn(*mut HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTestVtable {
        destroy: HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest::destroy,
        delete: |p0| unsafe {
            HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestWithChangesTest {
    pub base: HAMTMismatchedShapesTest,
}

impl HAMTMismatchedShapesTestWithChangesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let small = HAMTMismatchedShapesTest::make_small(this as *mut HAMTMismatchedShapesTest, 10, 20);
        let big = HAMTMismatchedShapesTest::make_big(this as *mut HAMTMismatchedShapesTest, 50, 5, 5);
        // Leaf(1) x Branch{1, 3}: only key 1 changes; key 3 is not in {small}.
        let mut result = HAMT::<i32, i32>::merge_into::<Option<unsafe fn(i32, i32) -> i32>>(
            &raw const small,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            big,
            Some(HAMTMismatchedShapesTest::max),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        small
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        361,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, small)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 2]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 50}, {2, 20}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [pair::<i32, i32>::with_u1(1, 50), pair::<i32, i32>::with_u1(2, 20)];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 2,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 2]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(small)".as_ptr(),
                    c"(std::map<int, int>{{1, 10}, {2, 20}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const small);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [pair::<i32, i32>::with_u1(1, 10), pair::<i32, i32>::with_u1(2, 20)];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 2,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        363,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Branch{1, 3} x Leaf(1): only key 1 changes; key 3 keeps its value.
        result = HAMT::<i32, i32>::merge_into::<Option<unsafe fn(i32, i32) -> i32>>(
            &raw const big,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            small,
            Some(HAMTMismatchedShapesTest::min),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        big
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, big)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 3]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 10}, {2, 5}, {3, 5}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [
                                        pair::<i32, i32>::with_u1(1, 10),
                                        pair::<i32, i32>::with_u1(2, 5),
                                        pair::<i32, i32>::with_u1(3, 5),
                                    ];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 3,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 3]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(big)".as_ptr(),
                    c"(std::map<int, int>{{1, 50}, {2, 5}, {3, 5}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const big);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [
                                        pair::<i32, i32>::with_u1(1, 50),
                                        pair::<i32, i32>::with_u1(2, 5),
                                        pair::<i32, i32>::with_u1(3, 5),
                                    ];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 3,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_mismatched_shapes_test_with_changes_test_test_info() {
    *HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTMismatchedShapesTestWithChangesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTMismatchedShapesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WithChanges".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    355,
                );
                t_2.live()
            },
            get_type_id_hamt_mismatched_shapes_test(),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                355,
            ),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                355,
            ),
            UniquePtrHAMTMismatchedShapesTestWithChangesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTMismatchedShapesTestWithChangesTest>>(TestFactoryImplVtable::<HAMTMismatchedShapesTestWithChangesTest>::new_hamt_mismatched_shapes_test_with_changes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTMismatchedShapesTestWithChangesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTMismatchedShapesTest::construct(this as *mut HAMTMismatchedShapesTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTMismatchedShapesTest::destroy(this as *mut HAMTMismatchedShapesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestWithChangesTestVtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTestWithChangesTest),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTestWithChangesTest),
    pub set_up: unsafe fn(*mut HAMTMismatchedShapesTestWithChangesTest),
    pub tear_down: unsafe fn(*mut HAMTMismatchedShapesTestWithChangesTest),
    pub test_body: unsafe fn(*mut HAMTMismatchedShapesTestWithChangesTest),
    pub setup: unsafe fn(*mut HAMTMismatchedShapesTestWithChangesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTMismatchedShapesTestWithChangesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTMismatchedShapesTestWithChangesTestVtable {
        destroy: HAMTMismatchedShapesTestWithChangesTest::destroy,
        delete: |p0| unsafe {
            HAMTMismatchedShapesTestWithChangesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTMismatchedShapesTestWithChangesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectDropsNonSharedKeysTest {
    pub base: HAMTTest,
}

impl HAMTTestIntersectDropsNonSharedKeysTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_a = HAMT::<i32, i32>::new();
        h_a = HAMT::<i32, i32>::insert(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            1,
            10,
        );
        h_a = HAMT::<i32, i32>::insert(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            20,
        );
        let mut h_b = HAMT::<i32, i32>::new();
        h_b = HAMT::<i32, i32>::insert(
            &raw const h_b,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            2,
            200,
        );
        h_b = HAMT::<i32, i32>::insert(
            &raw const h_b,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            3,
            300,
        );
        let mut max = HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure { _empty: 0 };
        let result_ab = HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure>(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_b,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"result_ab.find(1)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result_ab, &1),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"result_ab.find(2)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result_ab, &2),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*result_ab.find(2)".as_ptr(),
                c"200".as_ptr(),
                HAMT::<i32, i32>::find(&raw const result_ab, &2),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"result_ab.find(3)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMT::<i32, i32>::find(&raw const result_ab, &3),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result_ba = HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure>(
            &raw const h_b,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_a,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                rt::temp!(t_2, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result_ab)".as_ptr(),
                    c"ToMap(result_ba)".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result_ab);
                        t.live()
                    },
                    {
                        HAMTTest::to_map(t_2.p(), this as *mut HAMTTest, &raw const result_ba);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        390,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Disjoint and empty intersections produce an empty HAMT.
        let mut h_c = HAMT::<i32, i32>::new();
        h_c = HAMT::<i32, i32>::insert(
            &raw const h_c,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            99,
            990,
        );
        let disjoint = HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure>(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_c,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, HAMTIterator<i32, i32>);
                rt::temp!(t_2, HAMTIterator<i32, i32>);
                EqHelper::compare_2::<HAMTIterator<i32, i32>>(
                    &raw mut gtest_ar,
                    c"disjoint.begin()".as_ptr(),
                    c"disjoint.end()".as_ptr(),
                    {
                        HAMT::<i32, i32>::begin(t.p(), disjoint);
                        t.live()
                    },
                    {
                        HAMT::<i32, i32>::end(t_2.p(), disjoint);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let empty_res = HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure>(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            HAMT::<i32, i32>::new(),
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, HAMTIterator<i32, i32>);
                rt::temp!(t_2, HAMTIterator<i32, i32>);
                EqHelper::compare_2::<HAMTIterator<i32, i32>>(
                    &raw mut gtest_ar,
                    c"empty_res.begin()".as_ptr(),
                    c"empty_res.end()".as_ptr(),
                    {
                        HAMT::<i32, i32>::begin(t.p(), empty_res);
                        t.live()
                    },
                    {
                        HAMT::<i32, i32>::end(t_2.p(), empty_res);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        398,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_drops_non_shared_keys_test_test_info() {
    *HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIntersectDropsNonSharedKeysTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntersectDropsNonSharedKeys".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    372,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                372,
            ),
            UniquePtrHAMTTestIntersectDropsNonSharedKeysTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestIntersectDropsNonSharedKeysTest>>(TestFactoryImplVtable::<HAMTTestIntersectDropsNonSharedKeysTest>::new_hamt_test_intersect_drops_non_shared_keys_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestIntersectDropsNonSharedKeysTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectDropsNonSharedKeysTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIntersectDropsNonSharedKeysTest),
    pub delete: unsafe fn(*mut HAMTTestIntersectDropsNonSharedKeysTest),
    pub set_up: unsafe fn(*mut HAMTTestIntersectDropsNonSharedKeysTest),
    pub tear_down: unsafe fn(*mut HAMTTestIntersectDropsNonSharedKeysTest),
    pub test_body: unsafe fn(*mut HAMTTestIntersectDropsNonSharedKeysTest),
    pub setup: unsafe fn(*mut HAMTTestIntersectDropsNonSharedKeysTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestIntersectDropsNonSharedKeysTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestIntersectDropsNonSharedKeysTestVtable {
        destroy: HAMTTestIntersectDropsNonSharedKeysTest::destroy,
        delete: |p0| unsafe {
            HAMTTestIntersectDropsNonSharedKeysTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestIntersectDropsNonSharedKeysTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestIntersectDropsNonSharedKeysTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectWithoutChangesDoesNotAllocateTest {
    pub base: HAMTTest,
}

impl HAMTTestIntersectWithoutChangesDoesNotAllocateTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_a = HAMT::<i32, i32>::insert(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i,
            );
            h_b = HAMT::<i32, i32>::insert(
                &raw const h_b,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i - 1,
            );
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut max = HAMTTestIntersectWithoutChangesDoesNotAllocateTestTestBodyClosure { _empty: 0 };
        let result =
            HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTestTestBodyClosure>(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                h_b,
                &raw mut max,
            );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        h_a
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        414,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hA)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                rt::temp!(t_2, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"ToMap(hA)".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        HAMTTest::to_map(t_2.p(), this as *mut HAMTTest, &raw const h_a);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        415,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_without_changes_does_not_allocate_test_test_info() {
    *HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIntersectWithoutChangesDoesNotAllocateTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntersectWithoutChangesDoesNotAllocate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrHAMTTestIntersectWithoutChangesDoesNotAllocateTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestIntersectWithoutChangesDoesNotAllocateTest>>(TestFactoryImplVtable::<HAMTTestIntersectWithoutChangesDoesNotAllocateTest>::new_hamt_test_intersect_without_changes_does_not_allocate_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectWithoutChangesDoesNotAllocateTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestIntersectWithoutChangesDoesNotAllocateTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestIntersectWithoutChangesDoesNotAllocateTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectWithoutChangesDoesNotAllocateTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTest),
    pub delete: unsafe fn(*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTest),
    pub set_up: unsafe fn(*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTest),
    pub tear_down: unsafe fn(*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTest),
    pub test_body: unsafe fn(*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTest),
    pub setup: unsafe fn(*mut HAMTTestIntersectWithoutChangesDoesNotAllocateTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestIntersectWithoutChangesDoesNotAllocateTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestIntersectWithoutChangesDoesNotAllocateTestVtable {
        destroy: HAMTTestIntersectWithoutChangesDoesNotAllocateTest::destroy,
        delete: |p0| unsafe {
            HAMTTestIntersectWithoutChangesDoesNotAllocateTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestIntersectWithoutChangesDoesNotAllocateTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestIntersectWithoutChangesDoesNotAllocateTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestIntersectWithoutChangesDoesNotAllocateTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest {
    pub base: HAMTTest,
}

impl HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_b = HAMT::<i32, i32>::insert(
                &raw const h_b,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i,
            );
        }
        // hA only adds keys on top of hB, sharing all of hB's untouched subtrees.
        let mut h_a = h_b;
        for i in 200..260i32 {
            h_a = HAMT::<i32, i32>::insert(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i,
            );
        }
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut max = HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestTestBodyClosure { _empty: 0 };
        let result = HAMT::<i32, i32>::intersect::<
            *mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestTestBodyClosure,
        >(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_b,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        429,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        h_b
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        430,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, hB)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                rt::temp!(t_2, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"ToMap(hB)".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        HAMTTest::to_map(t_2.p(), this as *mut HAMTTest, &raw const h_b);
                        t_2.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        431,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_with_subset_returns_other_without_allocating_test_test_info() {
    *HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntersectWithSubsetReturnsOtherWithoutAllocating".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                418,
            ),
            UniquePtrHAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest>,
                >(TestFactoryImplVtable::<
                    HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest,
                >::new_hamt_test_intersect_with_subset_returns_other_without_allocating_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest),
    pub delete: unsafe fn(*mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest),
    pub set_up: unsafe fn(*mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest),
    pub tear_down: unsafe fn(*mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest),
    pub test_body: unsafe fn(*mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest),
    pub setup: unsafe fn(
        *mut HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestVtable {
        destroy: HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest::destroy,
        delete: |p0| unsafe {
            HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectCollisionsTest {
    pub base: HAMTTest,
}

impl HAMTTestIntersectCollisionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        let hash: usize = 0x1234;
        h_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_a, 1, 10, hash);
        h_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_a, 2, 20, hash);
        h_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_b, 2, 200, hash);
        h_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_b, 3, 300, hash);
        let mut max = HAMTTestIntersectCollisionsTestTestBodyClosure { _empty: 0 };
        let result = HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectCollisionsTestTestBodyClosure>(
            &raw const h_a,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            h_b,
            &raw mut max,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(result, 1, kHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, result, 1, hash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_mutrtcvoid::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(result, 2, kHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, result, 2, hash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(result, 2, kHash)".as_ptr(),
                c"200".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, result, 2, hash),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid_2::<i32>(
                &raw mut gtest_ar,
                c"FindWithHash(result, 3, kHash)".as_ptr(),
                c"nullptr".as_ptr(),
                &HAMTTest::find_with_hash(this as *const HAMTTest, result, 3, hash),
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        448,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_INTERSECT_COLLISIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_collisions_test_test_info() {
    *HAMT_TEST_INTERSECT_COLLISIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIntersectCollisionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntersectCollisions".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    434,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                434,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                434,
            ),
            UniquePtrHAMTTestIntersectCollisionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestIntersectCollisionsTest>>(
                    TestFactoryImplVtable::<HAMTTestIntersectCollisionsTest>::new_hamt_test_intersect_collisions_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectCollisionsTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestIntersectCollisionsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestIntersectCollisionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_INTERSECT_COLLISIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectCollisionsTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIntersectCollisionsTest),
    pub delete: unsafe fn(*mut HAMTTestIntersectCollisionsTest),
    pub set_up: unsafe fn(*mut HAMTTestIntersectCollisionsTest),
    pub tear_down: unsafe fn(*mut HAMTTestIntersectCollisionsTest),
    pub test_body: unsafe fn(*mut HAMTTestIntersectCollisionsTest),
    pub setup: unsafe fn(*mut HAMTTestIntersectCollisionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_INTERSECT_COLLISIONS_TEST_VTABLE: rt::Const<(rt::VTable<HAMTTestIntersectCollisionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTestIntersectCollisionsTestVtable {
            destroy: HAMTTestIntersectCollisionsTest::destroy,
            delete: |p0| unsafe {
                HAMTTestIntersectCollisionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HAMTTestIntersectCollisionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call for HAMTTestIntersectCollisionsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestIntersectCollisionsTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest {
    pub base: HAMTTest,
}

impl HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Keys share Level 0 and Level 1 bits (0) and diverge at Level 2.
        let hash1: usize = 0;
        let hash2 = (1u32 << 10) as usize;
        let hash3 = (2u32 << 10) as usize;
        let mut h_a = HAMT::<i32, i32>::new();
        h_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_a, 1, 10, hash1);
        h_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_a, 2, 20, hash2);
        let mut h_b = HAMT::<i32, i32>::new();
        h_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_b, 1, 5, hash1);
        h_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut h_b, 3, 30, hash3);
        let mut max = HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure { _empty: 0 };
        let mut result =
            HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure>(
                &raw const h_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                h_b,
                &raw mut max,
            );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::is_leaf_root(
                        this as *const HAMTTest,
                        result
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        467,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsLeafRoot(result)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 1]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 10}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [pair::<i32, i32>::with_u1(1, 10)];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 1,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        468,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Verify canonical tree invariants hold under further insertions.
        result = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut result, 2, 200, hash2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(result, 1, hash1)".as_ptr(),
                c"10".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, result, 1, hash1),
                &10,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        472,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(result, 2, hash2)".as_ptr(),
                c"200".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, result, 2, hash2),
                &200,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Max-depth 60-bit prefix collision (differing only in bits 60..63) must NOT
        // collapse its 12 Branch levels into a root Leaf.
        let hash_hi: usize = 1 << 60;
        let mut m_a = HAMT::<i32, i32>::new();
        m_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut m_a, 1, 10, hash1);
        m_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut m_a, 2, 20, hash_hi);
        m_a = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut m_a, 3, 30, 1);
        let mut m_b = HAMT::<i32, i32>::new();
        m_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut m_b, 1, 100, hash1);
        m_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut m_b, 2, 20, hash_hi);
        m_b = HAMTTest::insert_with_hash(this as *mut HAMTTest, &raw mut m_b, 4, 40, 2);
        let m_res =
            HAMT::<i32, i32>::intersect::<*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure>(
                &raw const m_a,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                m_b,
                &raw mut max,
            );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::is_leaf_root(
                        this as *const HAMTTest,
                        m_res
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        489,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsLeafRoot(m_res)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(m_res, 1, hash1)".as_ptr(),
                c"100".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, m_res, 1, hash1),
                &100,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"*FindWithHash(m_res, 2, hash_hi)".as_ptr(),
                c"20".as_ptr(),
                HAMTTest::find_with_hash(this as *const HAMTTest, m_res, 2, hash_hi),
                &20,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_deep_branch_collapses_to_canonical_leaf_test_test_info() {
    *HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntersectDeepBranchCollapsesToCanonicalLeaf".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    451,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                451,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                451,
            ),
            UniquePtrHAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest>>(TestFactoryImplVtable::<HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest>::new_hamt_test_intersect_deep_branch_collapses_to_canonical_leaf_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure {
    pub _empty: u8,
}

impl HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 { a.max(b) }
}

impl HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest),
    pub delete: unsafe fn(*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest),
    pub set_up: unsafe fn(*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest),
    pub tear_down: unsafe fn(*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest),
    pub test_body: unsafe fn(*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest),
    pub setup:
        unsafe fn(*mut HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestVtable {
        destroy: HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest::destroy,
        delete: |p0| unsafe {
            HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call for HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, a: i32, b: i32) -> i32 {
        HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestTestBodyClosure::call(this, a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestIntersectMismatchedShapesTest {
    pub base: HAMTMismatchedShapesTest,
}

impl HAMTMismatchedShapesTestIntersectMismatchedShapesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let small = HAMTMismatchedShapesTest::make_small(this as *mut HAMTMismatchedShapesTest, 10, 20);
        let big = HAMTMismatchedShapesTest::make_big(this as *mut HAMTMismatchedShapesTest, 5, 5, 5);
        // Leaf(1) x Branch{1, 3}: all keys in {small} are in {big} and unchanged.
        let allocated_before = Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        ));
        let mut result = HAMT::<i32, i32>::intersect::<Option<unsafe fn(i32, i32) -> i32>>(
            &raw const small,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            big,
            Some(HAMTMismatchedShapesTest::max),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"zone()->allocation_size()".as_ptr(),
                c"allocated_before".as_ptr(),
                &Zone::allocation_size(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                )),
                &raw const allocated_before,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(HAMTTest::same_root(
                        this as *const HAMTTest,
                        result,
                        small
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
                            __data: c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        503,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SameRoot(result, small)".as_ptr(),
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
        // Branch{1, 3} x Leaf(1): key 3 is dropped, leaving only keys 1 and 2.
        result = HAMT::<i32, i32>::intersect::<Option<unsafe fn(i32, i32) -> i32>>(
            &raw const big,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            small,
            Some(HAMTMismatchedShapesTest::min),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 2]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(result)".as_ptr(),
                    c"(std::map<int, int>{{1, 5}, {2, 5}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const result);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [pair::<i32, i32>::with_u1(1, 5), pair::<i32, i32>::with_u1(2, 5)];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 2,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32PairAllocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 3]);
                rt::temp!(t_3, MapI32I32PairAllocator);
                EqHelper::compare::<MapI32I32PairAllocator, MapI32I32PairAllocator>(
                    &raw mut gtest_ar,
                    c"ToMap(big)".as_ptr(),
                    c"(std::map<int, int>{{1, 5}, {2, 5}, {3, 5}})".as_ptr(),
                    {
                        HAMTTest::to_map(t.p(), this as *mut HAMTTest, &raw const big);
                        t.live()
                    },
                    {
                        MapI32I32PairAllocator::construct_with_il(
                            t_3.p(),
                            InitializerListI32Pair {
                                __begin: {
                                    t_2 = [
                                        pair::<i32, i32>::with_u1(1, 5),
                                        pair::<i32, i32>::with_u1(2, 5),
                                        pair::<i32, i32>::with_u1(3, 5),
                                    ];
                                    &raw const t_2
                                } as *const pair<i32, i32>,
                                __size: 3,
                            },
                            rt::zeroed!(less<i32>),
                        );
                        t_3.live()
                    },
                );
            }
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_mismatched_shapes_test_intersect_mismatched_shapes_test_test_info() {
    *HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTMismatchedShapesTestIntersectMismatchedShapesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTMismatchedShapesTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IntersectMismatchedShapes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    495,
                );
                t_2.live()
            },
            get_type_id_hamt_mismatched_shapes_test(),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                495,
            ),
            SuiteApiResolver::<HAMTMismatchedShapesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                495,
            ),
            UniquePtrHAMTMismatchedShapesTestIntersectMismatchedShapesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTMismatchedShapesTestIntersectMismatchedShapesTest>>(TestFactoryImplVtable::<HAMTMismatchedShapesTestIntersectMismatchedShapesTest>::new_hamt_mismatched_shapes_test_intersect_mismatched_shapes_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTMismatchedShapesTestIntersectMismatchedShapesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTMismatchedShapesTest::construct(this as *mut HAMTMismatchedShapesTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTMismatchedShapesTest::destroy(this as *mut HAMTMismatchedShapesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTMismatchedShapesTestIntersectMismatchedShapesTestVtable {
    pub destroy: unsafe fn(*mut HAMTMismatchedShapesTestIntersectMismatchedShapesTest),
    pub delete: unsafe fn(*mut HAMTMismatchedShapesTestIntersectMismatchedShapesTest),
    pub set_up: unsafe fn(*mut HAMTMismatchedShapesTestIntersectMismatchedShapesTest),
    pub tear_down: unsafe fn(*mut HAMTMismatchedShapesTestIntersectMismatchedShapesTest),
    pub test_body: unsafe fn(*mut HAMTMismatchedShapesTestIntersectMismatchedShapesTest),
    pub setup:
        unsafe fn(*mut HAMTMismatchedShapesTestIntersectMismatchedShapesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTMismatchedShapesTestIntersectMismatchedShapesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTMismatchedShapesTestIntersectMismatchedShapesTestVtable {
        destroy: HAMTMismatchedShapesTestIntersectMismatchedShapesTest::destroy,
        delete: |p0| unsafe {
            HAMTMismatchedShapesTestIntersectMismatchedShapesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTMismatchedShapesTestIntersectMismatchedShapesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIteratorTraversalTest {
    pub base: HAMTTest,
}

impl HAMTTestIteratorTraversalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut hamt = HAMT::<i32, i32>::new();
        hamt = HAMT::<i32, i32>::insert(
            &raw const hamt,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            10,
            1,
        );
        hamt = HAMT::<i32, i32>::insert(
            &raw const hamt,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            20,
            2,
        );
        hamt = HAMT::<i32, i32>::insert(
            &raw const hamt,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            30,
            3,
        );
        let mut count: i32 = 0;
        let mut sum_keys: i32 = 0;
        {
            let mut it = rt::room!(HAMTIterator<i32, i32>);
            HAMT::<i32, i32>::begin(&raw mut it, hamt);
            let _it = rt::guard(&raw mut it);
            while {
                rt::temp!(t, HAMTIterator<i32, i32>);
                HAMT::<i32, i32>::end(t.p(), hamt);
                HAMTIterator::<i32, i32>::ne(&raw const it, t.live())
            } {
                count = count.wrapping_add(1);
                sum_keys = sum_keys.wrapping_add(HAMTIterator::<i32, i32>::deref(&raw const it).first);
                HAMTIterator::<i32, i32>::inc(&raw mut it);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"count".as_ptr(), c"3".as_ptr(), &raw const count, &3);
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"sum_keys".as_ptr(),
                c"10 + 20 + 30".as_ptr(),
                &raw const sum_keys,
                &(10 + 20 + 30),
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        525,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_ITERATOR_TRAVERSAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_iterator_traversal_test_test_info() {
    *HAMT_TEST_ITERATOR_TRAVERSAL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIteratorTraversalTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorTraversal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    511,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                511,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                511,
            ),
            UniquePtrHAMTTestIteratorTraversalTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestIteratorTraversalTest>>(
                    TestFactoryImplVtable::<HAMTTestIteratorTraversalTest>::new_hamt_test_iterator_traversal_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestIteratorTraversalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_ITERATOR_TRAVERSAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIteratorTraversalTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIteratorTraversalTest),
    pub delete: unsafe fn(*mut HAMTTestIteratorTraversalTest),
    pub set_up: unsafe fn(*mut HAMTTestIteratorTraversalTest),
    pub tear_down: unsafe fn(*mut HAMTTestIteratorTraversalTest),
    pub test_body: unsafe fn(*mut HAMTTestIteratorTraversalTest),
    pub setup: unsafe fn(*mut HAMTTestIteratorTraversalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_ITERATOR_TRAVERSAL_TEST_VTABLE: rt::Const<(rt::VTable<HAMTTestIteratorTraversalTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: HAMTTestIteratorTraversalTestVtable {
            destroy: HAMTTestIteratorTraversalTest::destroy,
            delete: |p0| unsafe {
                HAMTTestIteratorTraversalTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: HAMTTestIteratorTraversalTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIteratorDeepStructureTest {
    pub base: HAMTTest,
}

impl HAMTTestIteratorDeepStructureTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Force a deep structure and ensure iterator doesn't crash or miss items
        let mut hamt = HAMT::<i32, i32>::new();
        let num_items: i32 = 2000;
        for i in 0..num_items {
            hamt = HAMT::<i32, i32>::insert(
                &raw const hamt,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ),
                i,
                i,
            );
        }
        let mut items_seen: i32 = 0;
        {
            let mut it = rt::room!(HAMTIterator<i32, i32>);
            HAMT::<i32, i32>::begin(&raw mut it, hamt);
            let _it = rt::guard(&raw mut it);
            while {
                rt::temp!(t, HAMTIterator<i32, i32>);
                HAMT::<i32, i32>::end(t.p(), hamt);
                HAMTIterator::<i32, i32>::ne(&raw const it, t.live())
            } {
                items_seen = items_seen.wrapping_add(1);
                // Verify key integrity
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"(*it).first".as_ptr(),
                        c"(*it).second".as_ptr(),
                        &HAMTIterator::<i32, i32>::deref(&raw const it).first,
                        &HAMTIterator::<i32, i32>::deref(&raw const it).second,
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
                                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                                540,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                HAMTIterator::<i32, i32>::inc(&raw mut it);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"items_seen".as_ptr(),
                c"kNumItems".as_ptr(),
                &raw const items_seen,
                &raw const num_items,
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
                        c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_iterator_deep_structure_test_test_info() {
    *HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHAMTTestIteratorDeepStructureTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HAMTTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorDeepStructure".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrHAMTTestIteratorDeepStructureTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HAMTTestIteratorDeepStructureTest>>(TestFactoryImplVtable::<HAMTTestIteratorDeepStructureTest>::new_hamt_test_iterator_deep_structure_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HAMTTestIteratorDeepStructureTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        HAMTTest::construct(this as *mut HAMTTest);
        *(this as *mut *const rt::Table) =
            &raw const HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { HAMTTest::destroy(this as *mut HAMTTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HAMTTestIteratorDeepStructureTestVtable {
    pub destroy: unsafe fn(*mut HAMTTestIteratorDeepStructureTest),
    pub delete: unsafe fn(*mut HAMTTestIteratorDeepStructureTest),
    pub set_up: unsafe fn(*mut HAMTTestIteratorDeepStructureTest),
    pub tear_down: unsafe fn(*mut HAMTTestIteratorDeepStructureTest),
    pub test_body: unsafe fn(*mut HAMTTestIteratorDeepStructureTest),
    pub setup: unsafe fn(*mut HAMTTestIteratorDeepStructureTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_VTABLE: rt::Const<(
    rt::VTable<HAMTTestIteratorDeepStructureTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HAMTTestIteratorDeepStructureTestVtable {
        destroy: HAMTTestIteratorDeepStructureTest::destroy,
        delete: |p0| unsafe {
            HAMTTestIteratorDeepStructureTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HAMTTestIteratorDeepStructureTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
