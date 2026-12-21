// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/maglev/hamt-unittest.cc

use std::ptr;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{MapI32I32Allocator, ne};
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
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::src::maglev::hamt::{HAMT, HAMTIterator, HAMTNodeType};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_hamt_mismatched_shapes_test, get_type_id_hamt_test,
};
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_ne_2, cmp_helper_ne_ptr_ptrrtcvoid,
    expect_eq, expect_eq_2, expect_false, expect_lt_4, expect_true, expect_true_2,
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
pub struct HAMTTest {
    pub base: TestWithZone,
}

rt::derives!(HAMTTest, base: TestWithZone);

impl HAMTTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    /// Helper to collect all items into a std::map for easy verification
    #[inline]
    pub unsafe fn to_map(&self, ret: Ptr<MapI32I32Allocator>, hamt: Ptr<HAMT<i32, i32>>) {
        ret.construct();
        let _result = rt::guard(ret);
        {
            rt::object!(HAMTIterator<i32, i32>, mut it = hamt.begin());
            while {
                rt::object!(HAMTIterator<i32, i32>, t = hamt.end());
                it.ne(t)
            } {
                let pair = it.deref();
                *ret.index_copy_2(pair.first.p()).m() = pair.second;
                it.inc();
            }
        }
        core::mem::forget(_result);
    }

    #[inline]
    pub unsafe fn insert_with_hash(
        &self,
        hamt: Ptr<HAMT<i32, i32>>,
        key: i32,
        value: i32,
        hash: usize,
    ) -> HAMT<i32, i32> {
        HAMT::with_root(hamt.insert_rec::<{ HAMT::<i32, i32>::MASK }>(
            self.zone(),
            hamt.root,
            key.p(),
            value.p(),
            hash,
            0,
        ))
    }

    #[inline]
    pub unsafe fn find_with_hash(&self, hamt: HAMT<i32, i32>, key: i32, hash: usize) -> Ptr<i32> {
        hamt.find_helper::<{ HAMT::<i32, i32>::MASK }>(hamt.root, key.p(), hash, 0)
    }

    #[inline]
    pub unsafe fn same_root(&self, a: HAMT<i32, i32>, b: HAMT<i32, i32>) -> bool { a.root.eq(b.root) }

    #[inline]
    pub unsafe fn is_leaf_root(&self, a: HAMT<i32, i32>) -> bool {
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
    type_info: ptr::null(),
    slots: HAMTTestVtable {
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
pub struct HAMTTestEmptyStateTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestEmptyStateTest, base: HAMTTest);

impl HAMTTestEmptyStateTest {
    pub unsafe fn test_body(&self) {
        let hamt = HAMT::<i32, i32>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, HAMTIterator<i32, i32>);
                hamt.begin(t.p());
                let a = t.live();
                rt::temp!(t_2, HAMTIterator<i32, i32>);
                hamt.end(t_2.p());
                EqHelper::compare::<_, HAMTIterator<i32, i32>, ()>(
                    gtest_ar.p(),
                    c"hamt.begin()".p(),
                    c"hamt.end()".p(),
                    a,
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        50,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"hamt.find(100)".p(), c"nullptr".p(), Ptr::to(&mut hamt.find(Ptr::to(&mut 100))), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    51,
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
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyState".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    47,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                47,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                47,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestEmptyStateTest>(TestFactoryImpl::<
                    HAMTTestEmptyStateTest,
                >::new_hamt_test_empty_state_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestEmptyStateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_EMPTY_STATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HAMTTestEmptyStateTestVtable {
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
pub struct HAMTTestBasicInsertAndFindTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestBasicInsertAndFindTest, base: HAMTTest);

impl HAMTTestBasicInsertAndFindTest {
    pub unsafe fn test_body(&self) {
        let h0 = HAMT::<i32, i32>::new();
        // Insert first element
        let h1 = h0.insert(self.zone(), 1, 100);
        // Verify h1 has it
        let val = h1.find(Ptr::to(&mut 1));
        assert_ne_2!(
            val.p(),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"val",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            62
        );
        expect_eq!(
            val,
            Ptr::to(&mut 100),
            i32,
            i32,
            c"*val",
            c"100",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            63
        );
        // Verify h0 is still empty (Persistence/Immutability)
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"h0.find(1)".p(), c"nullptr".p(), Ptr::to(&mut h0.find(Ptr::to(&mut 1))), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        66,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Insert second element
        let h2 = h1.insert(self.zone(), 2, 200);
        expect_eq!(
            h2.find(Ptr::to(&mut 1)),
            Ptr::to(&mut 100),
            i32,
            i32,
            c"*h2.find(1)",
            c"100",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            71
        );
        expect_eq!(
            h2.find(Ptr::to(&mut 2)),
            Ptr::to(&mut 200),
            i32,
            i32,
            c"*h2.find(2)",
            c"200",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            72
        );
        // Verify h1 didn't change
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"h1.find(2)".p(), c"nullptr".p(), Ptr::to(&mut h1.find(Ptr::to(&mut 2))), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    75,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_basic_insert_and_find_test_test_info() {
    *HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"BasicInsertAndFind".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    54,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                54,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                54,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestBasicInsertAndFindTest>(
                    TestFactoryImpl::<HAMTTestBasicInsertAndFindTest>::new_hamt_test_basic_insert_and_find_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestBasicInsertAndFindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_BASIC_INSERT_AND_FIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HAMTTestBasicInsertAndFindTestVtable {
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
pub struct HAMTTestOverwriteValuesTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestOverwriteValuesTest, base: HAMTTest);

impl HAMTTestOverwriteValuesTest {
    pub unsafe fn test_body(&self) {
        let mut h0 = HAMT::<i32, i32>::new();
        h0 = h0.insert(self.zone(), 42, 100);
        // Overwrite key 42 with 999
        let h1 = h0.insert(self.zone(), 42, 999);
        expect_eq!(
            h0.find(Ptr::to(&mut 42)),
            Ptr::to(&mut 100),
            i32,
            i32,
            c"*h0.find(42)",
            c"100",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            85
        );
        expect_eq_2!(
            h1.find(Ptr::to(&mut 42)),
            Ptr::to(&mut 999),
            i32,
            i32,
            c"*h1.find(42)",
            c"999",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            86
        );
    }
}

pub static HAMT_TEST_OVERWRITE_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_overwrite_values_test_test_info() {
    *HAMT_TEST_OVERWRITE_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OverwriteValues".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    78,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                78,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                78,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestOverwriteValuesTest>(
                    TestFactoryImpl::<HAMTTestOverwriteValuesTest>::new_hamt_test_overwrite_values_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestOverwriteValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_OVERWRITE_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HAMTTestOverwriteValuesTestVtable {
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
pub struct HAMTTestLargeInsertionToTriggerBranchingTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestLargeInsertionToTriggerBranchingTest, base: HAMTTest);

impl HAMTTestLargeInsertionToTriggerBranchingTest {
    pub unsafe fn test_body(&self) {
        // Insert enough items to force creation of Branch nodes and multiple levels.
        // The 5-bit window means 32 items could potentially fill one node,
        // so we go higher to force depth.
        let mut hamt = HAMT::<i32, i32>::new();
        rt::object!(expected = MapI32I32Allocator::construct());
        let mut i: i32 = 0;
        while i < 1000 {
            hamt = hamt.insert(self.zone(), i, i.wrapping_mul(2));
            *expected.index_copy_2(i.p()).m() = i.wrapping_mul(2);
            i = i.wrapping_add(1);
        }
        // Verify all items are present
        let begin = expected.begin_mut_2();
        let end = expected.end_mut_3();
        while ne(begin, end) {
            {
                let kv = begin.deref();
                let val = hamt.find(kv.first.p());
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_ptr_ptrrtcvoid::<i32>(c"val".p(), c"nullptr".p(), val.p(), Ptr::to(&mut Ptr::null())));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            let a = t.shl_i8_array::<20>(Ptr::new(rt::literal(b"Failed to find key \0"))).shl(kv.first);
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                                    104,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(a);
                        }
                        return;
                    }
                }
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"*val".p(), c"kv.second".p(), val, kv.second.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            105,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            begin.inc();
        }
        // Verify Iterator covers everything
        rt::object!(MapI32I32Allocator, mut actual = self.to_map(hamt.p()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<MapI32I32Allocator, MapI32I32Allocator, ()>(c"expected".p(), c"actual".p(), expected, actual.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    110,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_large_insertion_to_trigger_branching_test_test_info() {
    *HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"LargeInsertionToTriggerBranching".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 89)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 89), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 89), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestLargeInsertionToTriggerBranchingTest>(TestFactoryImpl::<HAMTTestLargeInsertionToTriggerBranchingTest>::new_hamt_test_large_insertion_to_trigger_branching_test())).0).release().cast())
    };
}

impl HAMTTestLargeInsertionToTriggerBranchingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_LARGE_INSERTION_TO_TRIGGER_BRANCHING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestLargeInsertionToTriggerBranchingTestVtable {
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
pub struct HAMTTestForceHashCollisionChainingTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestForceHashCollisionChainingTest, base: HAMTTest);

impl HAMTTestForceHashCollisionChainingTest {
    pub unsafe fn test_body(&self) {
        // Scenario: Two different keys have the EXACT same hash.
        // Expectation: They should live in the same Leaf node via the 'next' pointer.
        // We don't have access to internal Node pointers easily, but we verify
        // that both keys are retrievable despite the collision.

        let mut hamt = HAMT::<i32, i32>::new();
        let fixed_hash: usize = 0xDEADBEEF;
        // Insert Key 1
        hamt = self.insert_with_hash(hamt.p(), 1, 10, fixed_hash);
        // Insert Key 2 with SAME hash
        hamt = self.insert_with_hash(hamt.p(), 2, 20, fixed_hash);
        // Verify both exist
        let v1 = self.find_with_hash(hamt, 1, fixed_hash);
        let v2 = self.find_with_hash(hamt, 2, fixed_hash);
        assert_ne_2!(
            v1.p(),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"v1",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            132
        );
        assert_ne_2!(
            v2.p(),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"v2",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            133
        );
        expect_eq!(v1, Ptr::to(&mut 10), i32, i32, c"*v1", c"10", c"../../test/unittests/maglev/hamt-unittest.cc", 134);
        expect_eq!(v2, Ptr::to(&mut 20), i32, i32, c"*v2", c"20", c"../../test/unittests/maglev/hamt-unittest.cc", 135);
        // Verify non-existent key with same hash returns null
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"FindWithHash(hamt, 3, kFixedHash)".p(), c"nullptr".p(), Ptr::to(&mut self.find_with_hash(hamt, 3, fixed_hash)), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    138,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_force_hash_collision_chaining_test_test_info() {
    *HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForceHashCollision_Chaining".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 113), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestForceHashCollisionChainingTest>(TestFactoryImpl::<HAMTTestForceHashCollisionChainingTest>::new_hamt_test_force_hash_collision_chaining_test())).0).release().cast())
    };
}

impl HAMTTestForceHashCollisionChainingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_FORCE_HASH_COLLISION_CHAINING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestForceHashCollisionChainingTestVtable {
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
pub struct HAMTTestForceHashCollisionBranchSplitTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestForceHashCollisionBranchSplitTest, base: HAMTTest);

impl HAMTTestForceHashCollisionBranchSplitTest {
    pub unsafe fn test_body(&self) {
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
        hamt = self.insert_with_hash(hamt.p(), 1, 10, hash_a);
        hamt = self.insert_with_hash(hamt.p(), 2, 20, hash_b);
        // Both should be found
        expect_eq!(
            self.find_with_hash(hamt, 1, hash_a),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"*FindWithHash(hamt, 1, hashA)",
            c"10",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            160
        );
        expect_eq_2!(
            self.find_with_hash(hamt, 2, hash_b),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"*FindWithHash(hamt, 2, hashB)",
            c"20",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            161
        );
    }
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_force_hash_collision_branch_split_test_test_info() {
    *HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForceHashCollision_BranchSplit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 141)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 141), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 141), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestForceHashCollisionBranchSplitTest>(TestFactoryImpl::<HAMTTestForceHashCollisionBranchSplitTest>::new_hamt_test_force_hash_collision_branch_split_test())).0).release().cast())
    };
}

impl HAMTTestForceHashCollisionBranchSplitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_FORCE_HASH_COLLISION_BRANCH_SPLIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestForceHashCollisionBranchSplitTestVtable {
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
pub struct HAMTTestForceHashCollisionDeepRecursionTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestForceHashCollisionDeepRecursionTest, base: HAMTTest);

impl HAMTTestForceHashCollisionDeepRecursionTest {
    pub unsafe fn test_body(&self) {
        // Scenario: Force a collision that persists for several levels
        // to ensure the recursive insert_rec logic works.

        let mut h0 = HAMT::<i32, i32>::new();
        // Both hashes are 0 for the first 10 bits (Level 0 and Level 1).
        // They diverge at Level 2 (bits 10-14).
        let hash_a: usize = 0;
        let hash_b = (1i32 << 10) as usize; // 1024
        let mut h1 = self.insert_with_hash(h0.p(), 1, 100, hash_a);
        let h2 = self.insert_with_hash(h1.p(), 2, 200, hash_b);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"FindWithHash(h0, 1, hashA)".p(), c"nullptr".p(), Ptr::to(&mut self.find_with_hash(h0, 1, hash_a)), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        178,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"FindWithHash(h0, 2, hashB)".p(), c"nullptr".p(), Ptr::to(&mut self.find_with_hash(h0, 2, hash_b)), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        179,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            self.find_with_hash(h1, 1, hash_a),
            Ptr::to(&mut 100),
            i32,
            i32,
            c"*FindWithHash(h1, 1, hashA)",
            c"100",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            181
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"FindWithHash(h1, 2, hashB)".p(), c"nullptr".p(), Ptr::to(&mut self.find_with_hash(h1, 2, hash_b)), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        182,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            self.find_with_hash(h2, 1, hash_a),
            Ptr::to(&mut 100),
            i32,
            i32,
            c"*FindWithHash(h2, 1, hashA)",
            c"100",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            184
        );
        expect_eq_2!(
            self.find_with_hash(h2, 2, hash_b),
            Ptr::to(&mut 200),
            i32,
            i32,
            c"*FindWithHash(h2, 2, hashB)",
            c"200",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            185
        );
    }
}

pub static HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_force_hash_collision_deep_recursion_test_test_info() {
    *HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"ForceHashCollision_DeepRecursion".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 164), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestForceHashCollisionDeepRecursionTest>(TestFactoryImpl::<HAMTTestForceHashCollisionDeepRecursionTest>::new_hamt_test_force_hash_collision_deep_recursion_test())).0).release().cast())
    };
}

impl HAMTTestForceHashCollisionDeepRecursionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_FORCE_HASH_COLLISION_DEEP_RECURSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestForceHashCollisionDeepRecursionTestVtable {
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
pub struct HAMTTestUpdateInCollisionChainTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestUpdateInCollisionChainTest, base: HAMTTest);

impl HAMTTestUpdateInCollisionChainTest {
    pub unsafe fn test_body(&self) {
        // Scenario: We have a linked list of collisions. We update one of them.
        // This verifies that `insert_in_collision_list_rec` handles immutable updates
        // correctly (copying the path down the linked list).

        let mut h0 = HAMT::<i32, i32>::new();
        let hash: usize = 0x555;
        // Create chain: [Key1] -> [Key2] -> [Key3]
        h0 = self.insert_with_hash(h0.p(), 1, 10, hash);
        h0 = self.insert_with_hash(h0.p(), 2, 20, hash);
        h0 = self.insert_with_hash(h0.p(), 3, 30, hash);
        // Update Key 2 (middle of chain)
        let h1 = self.insert_with_hash(h0.p(), 2, 222, hash);
        // Verify h1 (New Tree)
        expect_eq!(
            self.find_with_hash(h1, 1, hash),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"*FindWithHash(h1, 1, kHash)",
            c"10",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            205
        );
        expect_eq!(
            self.find_with_hash(h1, 2, hash),
            Ptr::to(&mut 222),
            i32,
            i32,
            c"*FindWithHash(h1, 2, kHash)",
            c"222",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            206
        );
        expect_eq!(
            self.find_with_hash(h1, 3, hash),
            Ptr::to(&mut 30),
            i32,
            i32,
            c"*FindWithHash(h1, 3, kHash)",
            c"30",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            207
        );
        // Verify h0 (Old Tree) - Persistence Check
        let old_val = self.find_with_hash(h0, 2, hash);
        assert_ne_2!(
            old_val.p(),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"old_val",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            211
        );
        expect_eq_2!(
            old_val,
            Ptr::to(&mut 20),
            i32,
            i32,
            c"*old_val",
            c"20",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            212
        );
    }
}

pub static HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_update_in_collision_chain_test_test_info() {
    *HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"UpdateInCollisionChain".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    188,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                188,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                188,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestUpdateInCollisionChainTest>(
                    TestFactoryImpl::<HAMTTestUpdateInCollisionChainTest>::new_hamt_test_update_in_collision_chain_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestUpdateInCollisionChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_UPDATE_IN_COLLISION_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestUpdateInCollisionChainTestVtable {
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
pub struct HAMTTestMergeIntoIsLeftJoinTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestMergeIntoIsLeftJoinTest, base: HAMTTest);

impl HAMTTestMergeIntoIsLeftJoinTest {
    pub unsafe fn test_body(&self) {
        // Left Join (Keep all from A, update from B).

        let mut h_a = HAMT::<i32, i32>::new();
        h_a = h_a.insert(self.zone(), 1, 10);
        h_a = h_a.insert(self.zone(), 2, 20);
        let mut h_b = HAMT::<i32, i32>::new();
        h_b = h_b.insert(self.zone(), 2, 200);
        h_b = h_b.insert(self.zone(), 3, 300);
        let summer = |a: i32, b: i32| a.wrapping_add(b);
        // Perform merge: Result = A merge B
        let result = h_a.merge_into::<{ HAMT::<i32, i32>::MASK }>(self.zone(), h_b, summer);
        // 1 was in A, not B. Should remain 10.
        assert_ne_2!(
            Ptr::to(&mut result.find(Ptr::to(&mut 1))),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"result.find(1)",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            232
        );
        expect_eq!(
            result.find(Ptr::to(&mut 1)),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"*result.find(1)",
            c"10",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            233
        );
        // 2 was in both. Should be 20 + 200 = 220.
        assert_ne_2!(
            Ptr::to(&mut result.find(Ptr::to(&mut 2))),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"result.find(2)",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            236
        );
        expect_eq!(
            result.find(Ptr::to(&mut 2)),
            Ptr::to(&mut 220),
            i32,
            i32,
            c"*result.find(2)",
            c"220",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            237
        );
        // 3 was in B only. Since implementation iterates mapA (LHS),
        // it should NOT be in the result.
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"result.find(3)".p(), c"nullptr".p(), Ptr::to(&mut result.find(Ptr::to(&mut 3))), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    241,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_is_left_join_test_test_info() {
    *HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MergeIntoIsLeftJoin".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    215,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                215,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                215,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestMergeIntoIsLeftJoinTest>(
                    TestFactoryImpl::<HAMTTestMergeIntoIsLeftJoinTest>::new_hamt_test_merge_into_is_left_join_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestMergeIntoIsLeftJoinTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_MERGE_INTO_IS_LEFT_JOIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestMergeIntoIsLeftJoinTestVtable {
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
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest, base: HAMTTest);

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest {
    pub unsafe fn test_body(&self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_a = h_a.insert(self.zone(), i, i);
            // {hB} holds smaller values, so a max-merge into {hA} changes nothing.
            h_b = h_b.insert(self.zone(), i, i - 1);
        }
        let allocated_before = self.zone().allocation_size();
        let max = |a: i32, b: i32| a.max(b);
        let result = h_a.merge_into::<{ HAMT::<i32, i32>::MASK }>(self.zone(), h_b, max);
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            257
        );
        expect_true!(
            self.same_root(result, h_a),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, hA)",
            258
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, MapI32I32Allocator);
            self.to_map(t.p(), result.p());
            let a_2 = t.live();
            rt::temp!(t_2, MapI32I32Allocator);
            self.to_map(t_2.p(), h_a.p());
            EqHelper::compare::<_, MapI32I32Allocator, ()>(
                gtest_ar.p(),
                c"ToMap(result)".p(),
                c"ToMap(hA)".p(),
                a_2,
                t_2.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    259,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_without_changes_does_not_allocate_test_test_info() {
    *HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeIntoWithoutChangesDoesNotAllocate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 244), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateTest>(TestFactoryImpl::<HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest>::new_hamt_test_merge_into_without_changes_does_not_allocate_test())).0).release().cast())
    };
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestMergeIntoWithoutChangesDoesNotAllocateTestVtable {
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
pub struct HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest, base: HAMTTest);

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest {
    pub unsafe fn test_body(&self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        // Same hash for every key, so everything ends up in one collision chain.
        for i in 0..10i32 {
            h_a = self.insert_with_hash(h_a.p(), i, i, 0x1234);
            h_b = self.insert_with_hash(h_b.p(), i, i - 1, 0x1234);
        }
        let allocated_before = self.zone().allocation_size();
        let max = |a: i32, b: i32| a.max(b);
        let result = h_a.merge_into::<{ HAMT::<i32, i32>::MASK }>(self.zone(), h_b, max);
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            275
        );
        expect_true_2!(
            self.same_root(result, h_a),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, hA)",
            276
        );
    }
}

pub static HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_without_changes_does_not_allocate_with_collisions_test_test_info() {
    *HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeIntoWithoutChangesDoesNotAllocateWithCollisions".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 262)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 262), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 262), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest>(TestFactoryImpl::<HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest>::new_hamt_test_merge_into_without_changes_does_not_allocate_with_collisions_test())).0).release().cast())
    };
}

impl HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_MERGE_INTO_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_WITH_COLLISIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestMergeIntoWithoutChangesDoesNotAllocateWithCollisionsTestVtable {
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
pub struct HAMTTestMergeIntoWithOneChangeIsAPathCopyTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestMergeIntoWithOneChangeIsAPathCopyTest, base: HAMTTest);

impl HAMTTestMergeIntoWithOneChangeIsAPathCopyTest {
    pub unsafe fn test_body(&self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_a = h_a.insert(self.zone(), i, i);
            h_b = h_b.insert(self.zone(), i, i - 1);
        }
        // A single key now wins the merge.
        h_b = h_b.insert(self.zone(), 42, 4242);
        let allocated_before = self.zone().allocation_size();
        let max = |a: i32, b: i32| a.max(b);
        let result = h_a.merge_into::<{ HAMT::<i32, i32>::MASK }>(self.zone(), h_b, max);
        let allocated = self.zone().allocation_size().wrapping_sub(allocated_before);
        expect_false!(
            self.same_root(result, h_a),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, hA)",
            294
        );
        assert_ne_2!(
            Ptr::to(&mut result.find(Ptr::to(&mut 42))),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"result.find(42)",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            295
        );
        expect_eq!(
            result.find(Ptr::to(&mut 42)),
            Ptr::to(&mut 4242),
            i32,
            i32,
            c"*result.find(42)",
            c"4242",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            296
        );
        let mut i: i32 = 0;
        while i < 200 {
            'next: {
                if i == 42 {
                    break 'next;
                }
                assert_ne_2!(
                    Ptr::to(&mut result.find(i.p())),
                    Ptr::to(&mut Ptr::null()),
                    i32,
                    c"result.find(i)",
                    c"../../test/unittests/maglev/hamt-unittest.cc",
                    299
                );
                expect_eq_2!(
                    result.find(i.p()),
                    i.p(),
                    i32,
                    i32,
                    c"*result.find(i)",
                    c"i",
                    c"../../test/unittests/maglev/hamt-unittest.cc",
                    300
                );
            }
            i = i.wrapping_add(1);
        }
        // Only the path to the changed key is rebuilt, not the whole map. The bound
        // is deliberately loose; the point is that it does not scale with the size
        // of the map.
        expect_lt_4!(
            allocated.p(),
            Ptr::to(&mut 1024),
            c"allocated",
            c"1024u",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            305
        );
    }
}

pub static HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_merge_into_with_one_change_is_a_path_copy_test_test_info() {
    *HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeIntoWithOneChangeIsAPathCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 279)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 279), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 279), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestMergeIntoWithOneChangeIsAPathCopyTest>(TestFactoryImpl::<HAMTTestMergeIntoWithOneChangeIsAPathCopyTest>::new_hamt_test_merge_into_with_one_change_is_a_path_copy_test())).0).release().cast())
    };
}

impl HAMTTestMergeIntoWithOneChangeIsAPathCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_MERGE_INTO_WITH_ONE_CHANGE_IS_A_PATH_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestMergeIntoWithOneChangeIsAPathCopyTestVtable {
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
pub struct HAMTMismatchedShapesTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTMismatchedShapesTest, base: HAMTTest);

impl HAMTMismatchedShapesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_MISMATCHED_SHAPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }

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
    pub unsafe fn make_small(&self, v1: i32, v2: i32) -> HAMT<i32, i32> {
        let mut h = HAMT::<i32, i32>::new();
        h = self.insert_with_hash(h.p(), 1, v1, Self::HASH1);
        self.insert_with_hash(h.p(), 2, v2, Self::HASH2)
    }

    #[inline]
    pub unsafe fn make_big(&self, v1: i32, v2: i32, v3: i32) -> HAMT<i32, i32> {
        let mut h = HAMT::<i32, i32>::new();
        h = self.insert_with_hash(h.p(), 1, v1, Self::HASH1);
        h = self.insert_with_hash(h.p(), 3, v3, Self::HASH3);
        self.insert_with_hash(h.p(), 2, v2, Self::HASH2)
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
        type_info: ptr::null(),
        slots: HAMTMismatchedShapesTestVtable {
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
pub struct HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest {
    pub base: HAMTMismatchedShapesTest,
}

rt::derives!(HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest, base: HAMTMismatchedShapesTest);

impl HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest {
    pub unsafe fn test_body(&self) {
        let small = self.make_small(10, 20);
        let big = self.make_big(5, 5, 5);
        // Leaf(1) x Branch{1, 3}: MergeIntoLeaf.
        let mut allocated_before = self.zone().allocation_size();
        let mut result = small.merge_into_fn(self.zone(), big, Some(HAMTMismatchedShapesTest::max));
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            345
        );
        expect_true!(
            self.same_root(result, small),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, small)",
            346
        );
        // Branch{1, 3} x Leaf(1): merge_into_branch.
        allocated_before = self.zone().allocation_size();
        result = big.merge_into_fn(self.zone(), small, Some(HAMTMismatchedShapesTest::min));
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            351
        );
        expect_true_2!(
            self.same_root(result, big),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, big)",
            352
        );
    }
}

pub static HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_mismatched_shapes_test_without_changes_does_not_allocate_test_test_info() {
    *HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTMismatchedShapesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WithoutChangesDoesNotAllocate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 338)).0), get_type_id_hamt_mismatched_shapes_test(), SuiteApiResolver::<HAMTMismatchedShapesTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 338), SuiteApiResolver::<HAMTMismatchedShapesTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 338), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest>(TestFactoryImpl::<HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest>::new_hamt_mismatched_shapes_test_without_changes_does_not_allocate_test())).0).release().cast())
    };
}

impl HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTMismatchedShapesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_MISMATCHED_SHAPES_TEST_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTMismatchedShapesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTMismatchedShapesTestWithoutChangesDoesNotAllocateTestVtable {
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
pub struct HAMTMismatchedShapesTestWithChangesTest {
    pub base: HAMTMismatchedShapesTest,
}

rt::derives!(HAMTMismatchedShapesTestWithChangesTest, base: HAMTMismatchedShapesTest);

impl HAMTMismatchedShapesTestWithChangesTest {
    pub unsafe fn test_body(&self) {
        let small = self.make_small(10, 20);
        let big = self.make_big(50, 5, 5);
        // Leaf(1) x Branch{1, 3}: only key 1 changes; key 3 is not in {small}.
        let mut result = small.merge_into_fn(self.zone(), big, Some(HAMTMismatchedShapesTest::max));
        expect_false!(
            self.same_root(result, small),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, small)",
            361
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 2]);
                self.to_map(t.p(), result.p());
                let a = t.live();
                rt::temp!(t_3, MapI32I32Allocator);
                t_3.p().construct_with_il(
                    initializer_list::<pair<i32, i32>>::of({
                        t_2 = [pair::<i32, i32>::with_u1(1, 50), pair::<i32, i32>::with_u1(2, 20)];
                        t_2.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare::<_, MapI32I32Allocator, ()>(
                    gtest_ar.p(),
                    c"ToMap(result)".p(),
                    c"(std::map<int, int>{{1, 50}, {2, 20}})".p(),
                    a,
                    t_3.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        362,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 2]);
                self.to_map(t.p(), small.p());
                let a = t.live();
                rt::temp!(t_3, MapI32I32Allocator);
                t_3.p().construct_with_il(
                    initializer_list::<pair<i32, i32>>::of({
                        t_2 = [pair::<i32, i32>::with_u1(1, 10), pair::<i32, i32>::with_u1(2, 20)];
                        t_2.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare::<_, MapI32I32Allocator, ()>(
                    gtest_ar.p(),
                    c"ToMap(small)".p(),
                    c"(std::map<int, int>{{1, 10}, {2, 20}})".p(),
                    a,
                    t_3.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        363,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Branch{1, 3} x Leaf(1): only key 1 changes; key 3 keeps its value.
        result = big.merge_into_fn(self.zone(), small, Some(HAMTMismatchedShapesTest::min));
        expect_false!(
            self.same_root(result, big),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, big)",
            367
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 3]);
                self.to_map(t.p(), result.p());
                let a = t.live();
                rt::temp!(t_3, MapI32I32Allocator);
                t_3.p().construct_with_il(
                    initializer_list::<pair<i32, i32>>::of({
                        t_2 = [
                            pair::<i32, i32>::with_u1(1, 10),
                            pair::<i32, i32>::with_u1(2, 5),
                            pair::<i32, i32>::with_u1(3, 5),
                        ];
                        t_2.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare::<_, MapI32I32Allocator, ()>(
                    gtest_ar.p(),
                    c"ToMap(result)".p(),
                    c"(std::map<int, int>{{1, 10}, {2, 5}, {3, 5}})".p(),
                    a,
                    t_3.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        368,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, MapI32I32Allocator);
            let mut t_2 = rt::room!([pair<i32, i32>; 3]);
            self.to_map(t.p(), big.p());
            let a = t.live();
            rt::temp!(t_3, MapI32I32Allocator);
            t_3.p().construct_with_il(
                initializer_list::<pair<i32, i32>>::of({
                    t_2 = [
                        pair::<i32, i32>::with_u1(1, 50),
                        pair::<i32, i32>::with_u1(2, 5),
                        pair::<i32, i32>::with_u1(3, 5),
                    ];
                    t_2.p().raw()
                }),
                rt::zeroed!(less<i32>),
            );
            EqHelper::compare::<_, MapI32I32Allocator, ()>(
                gtest_ar.p(),
                c"ToMap(big)".p(),
                c"(std::map<int, int>{{1, 50}, {2, 5}, {3, 5}})".p(),
                a,
                t_3.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    369,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_mismatched_shapes_test_with_changes_test_test_info() {
    *HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTMismatchedShapesTest".p(), rt::zeroed!(allocator<i8>))).0), c"WithChanges".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 355)).0), get_type_id_hamt_mismatched_shapes_test(), SuiteApiResolver::<HAMTMismatchedShapesTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 355), SuiteApiResolver::<HAMTMismatchedShapesTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 355), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTMismatchedShapesTestWithChangesTest>(TestFactoryImpl::<HAMTMismatchedShapesTestWithChangesTest>::new_hamt_mismatched_shapes_test_with_changes_test())).0).release().cast())
    };
}

impl HAMTMismatchedShapesTestWithChangesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTMismatchedShapesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_MISMATCHED_SHAPES_TEST_WITH_CHANGES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTMismatchedShapesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTMismatchedShapesTestWithChangesTestVtable {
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
pub struct HAMTTestIntersectDropsNonSharedKeysTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIntersectDropsNonSharedKeysTest, base: HAMTTest);

impl HAMTTestIntersectDropsNonSharedKeysTest {
    pub unsafe fn test_body(&self) {
        let mut h_a = HAMT::<i32, i32>::new();
        h_a = h_a.insert(self.zone(), 1, 10);
        h_a = h_a.insert(self.zone(), 2, 20);
        let mut h_b = HAMT::<i32, i32>::new();
        h_b = h_b.insert(self.zone(), 2, 200);
        h_b = h_b.insert(self.zone(), 3, 300);
        let max = |a: i32, b: i32| a.max(b);
        let result_ab = h_a.intersect(self.zone(), h_b, max);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"result_ab.find(1)".p(), c"nullptr".p(), Ptr::to(&mut result_ab.find(Ptr::to(&mut 1))), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        384,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_ne_2!(
            Ptr::to(&mut result_ab.find(Ptr::to(&mut 2))),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"result_ab.find(2)",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            385
        );
        expect_eq!(
            result_ab.find(Ptr::to(&mut 2)),
            Ptr::to(&mut 200),
            i32,
            i32,
            c"*result_ab.find(2)",
            c"200",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            386
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"result_ab.find(3)".p(), c"nullptr".p(), Ptr::to(&mut result_ab.find(Ptr::to(&mut 3))), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        387,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let result_ba = h_b.intersect(self.zone(), h_a, max);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                self.to_map(t.p(), result_ab.p());
                let a_2 = t.live();
                rt::temp!(t_2, MapI32I32Allocator);
                self.to_map(t_2.p(), result_ba.p());
                EqHelper::compare::<_, MapI32I32Allocator, ()>(
                    gtest_ar.p(),
                    c"ToMap(result_ab)".p(),
                    c"ToMap(result_ba)".p(),
                    a_2,
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        390,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Disjoint and empty intersections produce an empty HAMT.
        let mut h_c = HAMT::<i32, i32>::new();
        h_c = h_c.insert(self.zone(), 99, 990);
        let disjoint = h_a.intersect(self.zone(), h_c, max);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, HAMTIterator<i32, i32>);
                disjoint.begin(t.p());
                let a_2 = t.live();
                rt::temp!(t_2, HAMTIterator<i32, i32>);
                disjoint.end(t_2.p());
                EqHelper::compare::<_, HAMTIterator<i32, i32>, ()>(
                    gtest_ar.p(),
                    c"disjoint.begin()".p(),
                    c"disjoint.end()".p(),
                    a_2,
                    t_2.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        396,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let empty_res = h_a.intersect(self.zone(), HAMT::<i32, i32>::new(), max);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, HAMTIterator<i32, i32>);
            empty_res.begin(t.p());
            let a_2 = t.live();
            rt::temp!(t_2, HAMTIterator<i32, i32>);
            empty_res.end(t_2.p());
            EqHelper::compare::<_, HAMTIterator<i32, i32>, ()>(
                gtest_ar.p(),
                c"empty_res.begin()".p(),
                c"empty_res.end()".p(),
                a_2,
                t_2.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    398,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_drops_non_shared_keys_test_test_info() {
    *HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntersectDropsNonSharedKeys".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 372)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 372), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 372), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIntersectDropsNonSharedKeysTest>(TestFactoryImpl::<HAMTTestIntersectDropsNonSharedKeysTest>::new_hamt_test_intersect_drops_non_shared_keys_test())).0).release().cast())
    };
}

impl HAMTTestIntersectDropsNonSharedKeysTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_INTERSECT_DROPS_NON_SHARED_KEYS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestIntersectDropsNonSharedKeysTestVtable {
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
pub struct HAMTTestIntersectWithoutChangesDoesNotAllocateTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIntersectWithoutChangesDoesNotAllocateTest, base: HAMTTest);

impl HAMTTestIntersectWithoutChangesDoesNotAllocateTest {
    pub unsafe fn test_body(&self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_a = h_a.insert(self.zone(), i, i);
            h_b = h_b.insert(self.zone(), i, i - 1);
        }
        let allocated_before = self.zone().allocation_size();
        let max = |a: i32, b: i32| a.max(b);
        let result = h_a.intersect(self.zone(), h_b, max);
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            413
        );
        expect_true!(
            self.same_root(result, h_a),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, hA)",
            414
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, MapI32I32Allocator);
            self.to_map(t.p(), result.p());
            let a_2 = t.live();
            rt::temp!(t_2, MapI32I32Allocator);
            self.to_map(t_2.p(), h_a.p());
            EqHelper::compare::<_, MapI32I32Allocator, ()>(
                gtest_ar.p(),
                c"ToMap(result)".p(),
                c"ToMap(hA)".p(),
                a_2,
                t_2.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    415,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_without_changes_does_not_allocate_test_test_info() {
    *HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntersectWithoutChangesDoesNotAllocate".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 401), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIntersectWithoutChangesDoesNotAllocateTest>(TestFactoryImpl::<HAMTTestIntersectWithoutChangesDoesNotAllocateTest>::new_hamt_test_intersect_without_changes_does_not_allocate_test())).0).release().cast())
    };
}

impl HAMTTestIntersectWithoutChangesDoesNotAllocateTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_INTERSECT_WITHOUT_CHANGES_DOES_NOT_ALLOCATE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestIntersectWithoutChangesDoesNotAllocateTestVtable {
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
pub struct HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest, base: HAMTTest);

impl HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest {
    pub unsafe fn test_body(&self) {
        let mut h_b = HAMT::<i32, i32>::new();
        for i in 0..200i32 {
            h_b = h_b.insert(self.zone(), i, i);
        }
        // hA only adds keys on top of hB, sharing all of hB's untouched subtrees.
        let mut h_a = h_b;
        for i in 200..260i32 {
            h_a = h_a.insert(self.zone(), i, i);
        }
        let allocated_before = self.zone().allocation_size();
        let max = |a: i32, b: i32| a.max(b);
        let result = h_a.intersect(self.zone(), h_b, max);
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            429
        );
        expect_true!(
            self.same_root(result, h_b),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, hB)",
            430
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, MapI32I32Allocator);
            self.to_map(t.p(), result.p());
            let a_2 = t.live();
            rt::temp!(t_2, MapI32I32Allocator);
            self.to_map(t_2.p(), h_b.p());
            EqHelper::compare::<_, MapI32I32Allocator, ()>(
                gtest_ar.p(),
                c"ToMap(result)".p(),
                c"ToMap(hB)".p(),
                a_2,
                t_2.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    431,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_with_subset_returns_other_without_allocating_test_test_info() {
    *HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntersectWithSubsetReturnsOtherWithoutAllocating".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 418), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest>(TestFactoryImpl::<HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest>::new_hamt_test_intersect_with_subset_returns_other_without_allocating_test())).0).release().cast())
    };
}

impl HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_INTERSECT_WITH_SUBSET_RETURNS_OTHER_WITHOUT_ALLOCATING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestIntersectWithSubsetReturnsOtherWithoutAllocatingTestVtable {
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
pub struct HAMTTestIntersectCollisionsTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIntersectCollisionsTest, base: HAMTTest);

impl HAMTTestIntersectCollisionsTest {
    pub unsafe fn test_body(&self) {
        let mut h_a = HAMT::<i32, i32>::new();
        let mut h_b = HAMT::<i32, i32>::new();
        let hash: usize = 0x1234;
        h_a = self.insert_with_hash(h_a.p(), 1, 10, hash);
        h_a = self.insert_with_hash(h_a.p(), 2, 20, hash);
        h_b = self.insert_with_hash(h_b.p(), 2, 200, hash);
        h_b = self.insert_with_hash(h_b.p(), 3, 300, hash);
        let max = |a: i32, b: i32| a.max(b);
        let result = h_a.intersect(self.zone(), h_b, max);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"FindWithHash(result, 1, kHash)".p(), c"nullptr".p(), Ptr::to(&mut self.find_with_hash(result, 1, hash)), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        445,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_ne_2!(
            Ptr::to(&mut self.find_with_hash(result, 2, hash)),
            Ptr::to(&mut Ptr::null()),
            i32,
            c"FindWithHash(result, 2, kHash)",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            446
        );
        expect_eq!(
            self.find_with_hash(result, 2, hash),
            Ptr::to(&mut 200),
            i32,
            i32,
            c"*FindWithHash(result, 2, kHash)",
            c"200",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            447
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<i32>(c"FindWithHash(result, 3, kHash)".p(), c"nullptr".p(), Ptr::to(&mut self.find_with_hash(result, 3, hash)), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    448,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_TEST_INTERSECT_COLLISIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_collisions_test_test_info() {
    *HAMT_TEST_INTERSECT_COLLISIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IntersectCollisions".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    434,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                434,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                434,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIntersectCollisionsTest>(
                    TestFactoryImpl::<HAMTTestIntersectCollisionsTest>::new_hamt_test_intersect_collisions_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestIntersectCollisionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_INTERSECT_COLLISIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HAMTTestIntersectCollisionsTestVtable {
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
pub struct HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest, base: HAMTTest);

impl HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest {
    pub unsafe fn test_body(&self) {
        // Keys share Level 0 and Level 1 bits (0) and diverge at Level 2.
        let hash1: usize = 0;
        let hash2 = (1u32 << 10) as usize;
        let hash3 = (2u32 << 10) as usize;
        let mut h_a = HAMT::<i32, i32>::new();
        h_a = self.insert_with_hash(h_a.p(), 1, 10, hash1);
        h_a = self.insert_with_hash(h_a.p(), 2, 20, hash2);
        let mut h_b = HAMT::<i32, i32>::new();
        h_b = self.insert_with_hash(h_b.p(), 1, 5, hash1);
        h_b = self.insert_with_hash(h_b.p(), 3, 30, hash3);
        let max = |a: i32, b: i32| a.max(b);
        let mut result = h_a.intersect(self.zone(), h_b, max);
        expect_true!(
            self.is_leaf_root(result),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"IsLeafRoot(result)",
            467
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 1]);
                self.to_map(t.p(), result.p());
                let a_2 = t.live();
                rt::temp!(t_3, MapI32I32Allocator);
                t_3.p().construct_with_il(
                    initializer_list::<pair<i32, i32>>::of({
                        t_2 = [pair::<i32, i32>::with_u1(1, 10)];
                        t_2.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare::<_, MapI32I32Allocator, ()>(
                    gtest_ar.p(),
                    c"ToMap(result)".p(),
                    c"(std::map<int, int>{{1, 10}})".p(),
                    a_2,
                    t_3.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        468,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Verify canonical tree invariants hold under further insertions.
        result = self.insert_with_hash(result.p(), 2, 200, hash2);
        expect_eq!(
            self.find_with_hash(result, 1, hash1),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"*FindWithHash(result, 1, hash1)",
            c"10",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            472
        );
        expect_eq!(
            self.find_with_hash(result, 2, hash2),
            Ptr::to(&mut 200),
            i32,
            i32,
            c"*FindWithHash(result, 2, hash2)",
            c"200",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            473
        );
        // Max-depth 60-bit prefix collision (differing only in bits 60..63) must NOT
        // collapse its 12 Branch levels into a root Leaf.
        let hash_hi: usize = 1 << 60;
        let mut m_a = HAMT::<i32, i32>::new();
        m_a = self.insert_with_hash(m_a.p(), 1, 10, hash1);
        m_a = self.insert_with_hash(m_a.p(), 2, 20, hash_hi);
        m_a = self.insert_with_hash(m_a.p(), 3, 30, 1);
        let mut m_b = HAMT::<i32, i32>::new();
        m_b = self.insert_with_hash(m_b.p(), 1, 100, hash1);
        m_b = self.insert_with_hash(m_b.p(), 2, 20, hash_hi);
        m_b = self.insert_with_hash(m_b.p(), 4, 40, 2);
        let m_res = m_a.intersect(self.zone(), m_b, max);
        expect_false!(
            self.is_leaf_root(m_res),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"IsLeafRoot(m_res)",
            489
        );
        expect_eq!(
            self.find_with_hash(m_res, 1, hash1),
            Ptr::to(&mut 100),
            i32,
            i32,
            c"*FindWithHash(m_res, 1, hash1)",
            c"100",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            490
        );
        expect_eq_2!(
            self.find_with_hash(m_res, 2, hash_hi),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"*FindWithHash(m_res, 2, hash_hi)",
            c"20",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            491
        );
    }
}

pub static HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_test_intersect_deep_branch_collapses_to_canonical_leaf_test_test_info() {
    *HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntersectDeepBranchCollapsesToCanonicalLeaf".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 451)).0), get_type_id_hamt_test(), SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 451), SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 451), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest>(TestFactoryImpl::<HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest>::new_hamt_test_intersect_deep_branch_collapses_to_canonical_leaf_test())).0).release().cast())
    };
}

impl HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_TEST_INTERSECT_DEEP_BRANCH_COLLAPSES_TO_CANONICAL_LEAF_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestIntersectDeepBranchCollapsesToCanonicalLeafTestVtable {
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
pub struct HAMTMismatchedShapesTestIntersectMismatchedShapesTest {
    pub base: HAMTMismatchedShapesTest,
}

rt::derives!(HAMTMismatchedShapesTestIntersectMismatchedShapesTest, base: HAMTMismatchedShapesTest);

impl HAMTMismatchedShapesTestIntersectMismatchedShapesTest {
    pub unsafe fn test_body(&self) {
        let small = self.make_small(10, 20);
        let big = self.make_big(5, 5, 5);
        // Leaf(1) x Branch{1, 3}: all keys in {small} are in {big} and unchanged.
        let allocated_before = self.zone().allocation_size();
        let mut result = small.intersect_fn(self.zone(), big, Some(HAMTMismatchedShapesTest::max));
        expect_eq!(
            Ptr::to(&mut self.zone().allocation_size()),
            allocated_before.p(),
            usize,
            usize,
            c"zone()->allocation_size()",
            c"allocated_before",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            502
        );
        expect_true!(
            self.same_root(result, small),
            c"../../test/unittests/maglev/hamt-unittest.cc",
            c"SameRoot(result, small)",
            503
        );
        // Branch{1, 3} x Leaf(1): key 3 is dropped, leaving only keys 1 and 2.
        result = big.intersect_fn(self.zone(), small, Some(HAMTMismatchedShapesTest::min));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, MapI32I32Allocator);
                let mut t_2 = rt::room!([pair<i32, i32>; 2]);
                self.to_map(t.p(), result.p());
                let a = t.live();
                rt::temp!(t_3, MapI32I32Allocator);
                t_3.p().construct_with_il(
                    initializer_list::<pair<i32, i32>>::of({
                        t_2 = [pair::<i32, i32>::with_u1(1, 5), pair::<i32, i32>::with_u1(2, 5)];
                        t_2.p().raw()
                    }),
                    rt::zeroed!(less<i32>),
                );
                EqHelper::compare::<_, MapI32I32Allocator, ()>(
                    gtest_ar.p(),
                    c"ToMap(result)".p(),
                    c"(std::map<int, int>{{1, 5}, {2, 5}})".p(),
                    a,
                    t_3.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                        507,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, MapI32I32Allocator);
            let mut t_2 = rt::room!([pair<i32, i32>; 3]);
            self.to_map(t.p(), big.p());
            let a = t.live();
            rt::temp!(t_3, MapI32I32Allocator);
            t_3.p().construct_with_il(
                initializer_list::<pair<i32, i32>>::of({
                    t_2 = [
                        pair::<i32, i32>::with_u1(1, 5),
                        pair::<i32, i32>::with_u1(2, 5),
                        pair::<i32, i32>::with_u1(3, 5),
                    ];
                    t_2.p().raw()
                }),
                rt::zeroed!(less<i32>),
            );
            EqHelper::compare::<_, MapI32I32Allocator, ()>(
                gtest_ar.p(),
                c"ToMap(big)".p(),
                c"(std::map<int, int>{{1, 5}, {2, 5}, {3, 5}})".p(),
                a,
                t_3.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                    508,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_hamt_mismatched_shapes_test_intersect_mismatched_shapes_test_test_info() {
    *HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HAMTMismatchedShapesTest".p(), rt::zeroed!(allocator<i8>))).0), c"IntersectMismatchedShapes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/maglev/hamt-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 495)).0), get_type_id_hamt_mismatched_shapes_test(), SuiteApiResolver::<HAMTMismatchedShapesTest>::get_set_up_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 495), SuiteApiResolver::<HAMTMismatchedShapesTest>::get_tear_down_case_or_suite(c"../../test/unittests/maglev/hamt-unittest.cc".p(), 495), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHAMTMismatchedShapesTestIntersectMismatchedShapesTest>(TestFactoryImpl::<HAMTMismatchedShapesTestIntersectMismatchedShapesTest>::new_hamt_mismatched_shapes_test_intersect_mismatched_shapes_test())).0).release().cast())
    };
}

impl HAMTMismatchedShapesTestIntersectMismatchedShapesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTMismatchedShapesTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HAMT_MISMATCHED_SHAPES_TEST_INTERSECT_MISMATCHED_SHAPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTMismatchedShapesTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTMismatchedShapesTestIntersectMismatchedShapesTestVtable {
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
pub struct HAMTTestIteratorTraversalTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIteratorTraversalTest, base: HAMTTest);

impl HAMTTestIteratorTraversalTest {
    pub unsafe fn test_body(&self) {
        let mut hamt = HAMT::<i32, i32>::new();
        hamt = hamt.insert(self.zone(), 10, 1);
        hamt = hamt.insert(self.zone(), 20, 2);
        hamt = hamt.insert(self.zone(), 30, 3);
        let mut count: i32 = 0;
        let mut sum_keys: i32 = 0;
        {
            rt::object!(HAMTIterator<i32, i32>, mut it = hamt.begin());
            while {
                rt::object!(HAMTIterator<i32, i32>, t = hamt.end());
                it.ne(t)
            } {
                count = count.wrapping_add(1);
                sum_keys = sum_keys.wrapping_add(it.deref().first);
                it.inc();
            }
        }
        expect_eq!(
            count.p(),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"count",
            c"3",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            524
        );
        expect_eq_2!(
            sum_keys.p(),
            Ptr::to(&mut (10 + 20 + 30)),
            i32,
            i32,
            c"sum_keys",
            c"10 + 20 + 30",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            525
        );
    }
}

pub static HAMT_TEST_ITERATOR_TRAVERSAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_iterator_traversal_test_test_info() {
    *HAMT_TEST_ITERATOR_TRAVERSAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IteratorTraversal".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    511,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                511,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                511,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIteratorTraversalTest>(
                    TestFactoryImpl::<HAMTTestIteratorTraversalTest>::new_hamt_test_iterator_traversal_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestIteratorTraversalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_ITERATOR_TRAVERSAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: HAMTTestIteratorTraversalTestVtable {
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
pub struct HAMTTestIteratorDeepStructureTest {
    pub base: HAMTTest,
}

rt::derives!(HAMTTestIteratorDeepStructureTest, base: HAMTTest);

impl HAMTTestIteratorDeepStructureTest {
    pub unsafe fn test_body(&self) {
        // Force a deep structure and ensure iterator doesn't crash or miss items
        let mut hamt = HAMT::<i32, i32>::new();
        let num_items: i32 = 2000;
        for i in 0..num_items {
            hamt = hamt.insert(self.zone(), i, i);
        }
        let mut items_seen: i32 = 0;
        {
            rt::object!(HAMTIterator<i32, i32>, mut it = hamt.begin());
            while {
                rt::object!(HAMTIterator<i32, i32>, t = hamt.end());
                it.ne(t)
            } {
                {
                    items_seen = items_seen.wrapping_add(1);
                    // Verify key integrity
                    expect_eq_2!(
                        Ptr::to(&mut it.deref().first),
                        Ptr::to(&mut it.deref().second),
                        i32,
                        i32,
                        c"(*it).first",
                        c"(*it).second",
                        c"../../test/unittests/maglev/hamt-unittest.cc",
                        540
                    );
                }
                it.inc();
            }
        }
        expect_eq_2!(
            items_seen.p(),
            num_items.p(),
            i32,
            i32,
            c"items_seen",
            c"kNumItems",
            c"../../test/unittests/maglev/hamt-unittest.cc",
            542
        );
    }
}

pub static HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_hamt_test_iterator_deep_structure_test_test_info() {
    *HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"HAMTTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IteratorDeepStructure".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    528,
                ))
                .0,
            ),
            get_type_id_hamt_test(),
            SuiteApiResolver::<HAMTTest>::get_set_up_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                528,
            ),
            SuiteApiResolver::<HAMTTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/maglev/hamt-unittest.cc".p(),
                528,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrHAMTTestIteratorDeepStructureTest>(
                    TestFactoryImpl::<HAMTTestIteratorDeepStructureTest>::new_hamt_test_iterator_deep_structure_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl HAMTTestIteratorDeepStructureTest {
    #[inline]
    pub unsafe fn construct(&self) {
        HAMTTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(HAMT_TEST_ITERATOR_DEEP_STRUCTURE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { HAMTTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: HAMTTestIteratorDeepStructureTestVtable {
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
