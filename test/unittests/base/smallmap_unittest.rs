// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map_unittest.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From test/unittests/base/smallmap-unittest.cc

use std::ptr;
use crate::include::v8_maybe::New;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeI32I32HashValueType, HashNodeI32String, __hash_const_iterator, __hash_iterator};
use crate::lib::memory::{
    UniquePtrSmallMapTestAssignmentOperatorTest, UniquePtrSmallMapTestCopyConstructorTest,
    UniquePtrSmallMapTestDefaultEqualKeyWorksTest, UniquePtrSmallMapTestEmplaceTest,
    UniquePtrSmallMapTestEraseReturnsIteratorFollowingRemovedElementTest, UniquePtrSmallMapTestEraseTest,
    UniquePtrSmallMapTestGeneralTest, UniquePtrSmallMapTestInsertRangeTest, UniquePtrSmallMapTestInsertTest,
    UniquePtrSmallMapTestMoveOnlyValueTypeTest, UniquePtrSmallMapTestNonHashMapTest,
    UniquePtrSmallMapTestPostFixIteratorIncrementTest,
    UniquePtrSmallMapTestSubclassInitializationWithFunctionObjectTest,
    UniquePtrSmallMapTestSubclassInitializationWithFunctionPointerTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::tree::{TreeIteratorUsizeMoveOnlyType, TreeNodeI32I32ValueType, __tree_iterator};
use crate::lib::unordered_map::UnorderedMapI32I32;
use crate::lib::utility::{make_pair, make_pair_3, pair};
use crate::opaque::__value_type;
use crate::src::base::small_map::{
    SmallMap, SmallMapConstIteratorI32, SmallMapFn, SmallMapI32MoveOnlyType, SmallMapI32String,
    SmallMapIteratorI32Pair, SmallMapIteratorI8, SmallMapMap, SmallMapUnorderedMapAddItemInitializer,
    SmallMapUsizeMoveOnlyType,
};
use crate::test_::unittests::copies::opaque::select_equal_key_equal_key;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_true, expect_eq,
    expect_eq_2, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map_unittest.h" in chromium.
// Keep in sync, especially when fixing bugs.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestGeneralTest {
    pub base: Test,
}

rt::derives!(SmallMapTestGeneralTest, base: Test);

impl SmallMapTestGeneralTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMap<UnorderedMapI32I32>, m = <SmallMap<UnorderedMapI32I32>>::new());
        expect_true!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 21);
        *m.index(Ptr::to(&mut 0)).m() = 5;
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 25);
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.size()",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            26
        );
        *m.index(Ptr::to(&mut 9)).m() = 2;
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 30);
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"m.size()",
            c"2u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            31
        );
        expect_eq!(
            m.index(Ptr::to(&mut 9)),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[9]",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            33
        );
        expect_eq!(
            m.index(Ptr::to(&mut 0)),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"m[0]",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            34
        );
        expect_false!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 35);
        let mut iter = m.begin_mut();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            38
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iter->first",
            c"0",
            c"../../test/unittests/base/smallmap-unittest.cc",
            39
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"iter->second",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            40
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            42
        );
        expect_eq!(
            iter.deref().first.p(),
            Ptr::to(&mut 9),
            i32,
            i32,
            c"(*iter).first",
            c"9",
            c"../../test/unittests/base/smallmap-unittest.cc",
            43
        );
        expect_eq!(
            iter.deref().second.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"(*iter).second",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            44
        );
        iter.inc();
        expect_true!(
            iter.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter == m.end()",
            46
        );
        *m.index(Ptr::to(&mut 8)).m() = 23;
        *m.index(Ptr::to(&mut 1234)).m() = 90;
        *m.index(Ptr::to(&mut -5)).m() = 6;
        expect_eq!(
            m.index(Ptr::to(&mut 9)),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[9]",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            52
        );
        expect_eq!(
            m.index(Ptr::to(&mut 0)),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"m[0]",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            53
        );
        expect_eq!(
            m.index(Ptr::to(&mut 1234)),
            Ptr::to(&mut 90),
            i32,
            i32,
            c"m[1234]",
            c"90",
            c"../../test/unittests/base/smallmap-unittest.cc",
            54
        );
        expect_eq!(
            m.index(Ptr::to(&mut 8)),
            Ptr::to(&mut 23),
            i32,
            i32,
            c"m[8]",
            c"23",
            c"../../test/unittests/base/smallmap-unittest.cc",
            55
        );
        expect_eq!(
            m.index(Ptr::to(&mut -5)),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"m[-5]",
            c"6",
            c"../../test/unittests/base/smallmap-unittest.cc",
            56
        );
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"m.size()",
            c"5u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            57
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 58);
        expect_true!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 59);
        iter = m.begin_mut();
        for _ in 0..5i32 {
            expect_true!(
                !iter.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(m.end_mut()),
                c"../../test/unittests/base/smallmap-unittest.cc",
                c"iter != m.end()",
                63
            );
            iter.inc();
        }
        expect_true!(
            iter.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter == m.end()",
            66
        );
        let ref_ = m.p();
        expect_true!(
            !ref_.find(Ptr::to(&mut 1234)).eq::<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>(Ptr::to(
                &mut SmallMapConstIteratorI32::new(m.end_mut())
            )),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"ref.find(1234) != m.end()",
            69
        );
        expect_true_2!(
            ref_.find(Ptr::to(&mut 5678)).eq::<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>(Ptr::to(
                &mut SmallMapConstIteratorI32::new(m.end_mut())
            )),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"ref.find(5678) == m.end()",
            70
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"General".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    18,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                18,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestGeneralTest>(TestFactoryImpl::<
                    SmallMapTestGeneralTest,
                >::new_small_map_test_general_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestGeneralTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_GENERAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestGeneralTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestGeneralTest),
    pub delete: unsafe fn(*mut SmallMapTestGeneralTest),
    pub set_up: unsafe fn(*mut SmallMapTestGeneralTest),
    pub tear_down: unsafe fn(*mut SmallMapTestGeneralTest),
    pub test_body: unsafe fn(*mut SmallMapTestGeneralTest),
    pub setup: unsafe fn(*mut SmallMapTestGeneralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_GENERAL_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestGeneralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallMapTestGeneralTestVtable {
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
pub struct SmallMapTestPostFixIteratorIncrementTest {
    pub base: Test,
}

rt::derives!(SmallMapTestPostFixIteratorIncrementTest, base: Test);

impl SmallMapTestPostFixIteratorIncrementTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMap<UnorderedMapI32I32>, m = <SmallMap<UnorderedMapI32I32>>::new());
        *m.index(Ptr::to(&mut 0)).m() = 5;
        *m.index(Ptr::to(&mut 2)).m() = 3;
        {
            let iter = m.begin_mut();
            let last = iter.post_inc(0);
            last.inc();
            expect_true_2!(
                last.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(iter),
                c"../../test/unittests/base/smallmap-unittest.cc",
                c"last == iter",
                82
            );
        }
        let iter = SmallMapConstIteratorI32::new(m.begin_mut());
        let last = iter.post_inc(0);
        last.inc();
        expect_true_2!(
            last.eq::<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>(iter.p()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"last == iter",
            89
        );
    }
}

pub static SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_post_fix_iterator_increment_test_test_info() {
    *SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"PostFixIteratorIncrement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/smallmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 73)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 73), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 73), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestPostFixIteratorIncrementTest>(TestFactoryImpl::<SmallMapTestPostFixIteratorIncrementTest>::new_small_map_test_post_fix_iterator_increment_test())).0).release().cast())
    };
}

impl SmallMapTestPostFixIteratorIncrementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestPostFixIteratorIncrementTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub delete: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub set_up: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub tear_down: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub test_body: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub setup: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestPostFixIteratorIncrementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestPostFixIteratorIncrementTestVtable {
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

/// Based on the General testcase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestCopyConstructorTest {
    pub base: Test,
}

rt::derives!(SmallMapTestCopyConstructorTest, base: Test);

impl SmallMapTestCopyConstructorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMap<UnorderedMapI32I32>, src = <SmallMap<UnorderedMapI32I32>>::new());
        {
            rt::object!(SmallMap<UnorderedMapI32I32>, m = <SmallMap<UnorderedMapI32I32>>::construct_copy(src.p()));
            expect_true_2!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 99);
        }
        *src.index(Ptr::to(&mut 0)).m() = 5;
        {
            rt::object!(SmallMap<UnorderedMapI32I32>, m = <SmallMap<UnorderedMapI32I32>>::construct_copy(src.p()));
            expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 106);
            expect_eq_2!(
                Ptr::to(&mut m.size()),
                Ptr::to(&mut 1),
                usize,
                u32,
                c"m.size()",
                c"1u",
                c"../../test/unittests/base/smallmap-unittest.cc",
                107
            );
        }
        *src.index(Ptr::to(&mut 9)).m() = 2;
        {
            rt::object!(SmallMap<UnorderedMapI32I32>, m = <SmallMap<UnorderedMapI32I32>>::construct_copy(src.p()));
            expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 114);
            expect_eq!(
                Ptr::to(&mut m.size()),
                Ptr::to(&mut 2),
                usize,
                u32,
                c"m.size()",
                c"2u",
                c"../../test/unittests/base/smallmap-unittest.cc",
                115
            );
            expect_eq!(
                m.index(Ptr::to(&mut 9)),
                Ptr::to(&mut 2),
                i32,
                i32,
                c"m[9]",
                c"2",
                c"../../test/unittests/base/smallmap-unittest.cc",
                117
            );
            expect_eq!(
                m.index(Ptr::to(&mut 0)),
                Ptr::to(&mut 5),
                i32,
                i32,
                c"m[0]",
                c"5",
                c"../../test/unittests/base/smallmap-unittest.cc",
                118
            );
            expect_false_2!(
                m.using_full_map(),
                c"../../test/unittests/base/smallmap-unittest.cc",
                c"m.UsingFullMap()",
                119
            );
        }
        *src.index(Ptr::to(&mut 8)).m() = 23;
        *src.index(Ptr::to(&mut 1234)).m() = 90;
        *src.index(Ptr::to(&mut -5)).m() = 6;
        rt::object!(SmallMap<UnorderedMapI32I32>, m = <SmallMap<UnorderedMapI32I32>>::construct_copy(src.p()));
        expect_eq!(
            m.index(Ptr::to(&mut 9)),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[9]",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            128
        );
        expect_eq!(
            m.index(Ptr::to(&mut 0)),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"m[0]",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            129
        );
        expect_eq!(
            m.index(Ptr::to(&mut 1234)),
            Ptr::to(&mut 90),
            i32,
            i32,
            c"m[1234]",
            c"90",
            c"../../test/unittests/base/smallmap-unittest.cc",
            130
        );
        expect_eq!(
            m.index(Ptr::to(&mut 8)),
            Ptr::to(&mut 23),
            i32,
            i32,
            c"m[8]",
            c"23",
            c"../../test/unittests/base/smallmap-unittest.cc",
            131
        );
        expect_eq!(
            m.index(Ptr::to(&mut -5)),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"m[-5]",
            c"6",
            c"../../test/unittests/base/smallmap-unittest.cc",
            132
        );
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"m.size()",
            c"5u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            133
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 134);
        expect_true_2!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 135);
    }
}

pub static SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_copy_constructor_test_test_info() {
    *SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopyConstructor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    94,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                94,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestCopyConstructorTest>(
                    TestFactoryImpl::<SmallMapTestCopyConstructorTest>::new_small_map_test_copy_constructor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestCopyConstructorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_VTABLE));
        // Based on the General testcase.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestCopyConstructorTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub delete: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub set_up: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub tear_down: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub test_body: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub setup: unsafe fn(*mut SmallMapTestCopyConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_VTABLE: rt::Const<
    (rt::VTable<SmallMapTestCopyConstructorTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestCopyConstructorTestVtable {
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

pub unsafe fn small_map_is_subset(a: Ptr<SmallMap<UnorderedMapI32I32>>, b: Ptr<SmallMap<UnorderedMapI32I32>>) -> bool {
    let it = a.begin();
    while !it.eq::<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>(Ptr::to(&mut a.end())) {
        let it_in_b = b.find(it.arrow().first.p());
        if it_in_b.eq::<__hash_const_iterator<Ptr<HashNodeI32I32HashValueType>>>(Ptr::to(&mut b.end()))
            || it_in_b.arrow().second != it.arrow().second
        {
            return false;
        }
        it.inc();
    }
    true
}

pub unsafe fn small_map_equal(a: Ptr<SmallMap<UnorderedMapI32I32>>, b: Ptr<SmallMap<UnorderedMapI32I32>>) -> bool {
    small_map_is_subset(a, b) && small_map_is_subset(b, a)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestAssignmentOperatorTest {
    pub base: Test,
}

rt::derives!(SmallMapTestAssignmentOperatorTest, base: Test);

impl SmallMapTestAssignmentOperatorTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMap<UnorderedMapI32I32>, src_small = <SmallMap<UnorderedMapI32I32>>::new());
        rt::scoped!(SmallMap<UnorderedMapI32I32>, src_large = <SmallMap<UnorderedMapI32I32>>::new());
        *src_small.index(Ptr::to(&mut 1)).m() = 20;
        *src_small.index(Ptr::to(&mut 2)).m() = 21;
        *src_small.index(Ptr::to(&mut 3)).m() = 22;
        expect_false!(
            src_small.using_full_map(),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"src_small.UsingFullMap()",
            162
        );
        *src_large.index(Ptr::to(&mut 1)).m() = 20;
        *src_large.index(Ptr::to(&mut 2)).m() = 21;
        *src_large.index(Ptr::to(&mut 3)).m() = 22;
        *src_large.index(Ptr::to(&mut 5)).m() = 23;
        *src_large.index(Ptr::to(&mut 6)).m() = 24;
        *src_large.index(Ptr::to(&mut 7)).m() = 25;
        expect_true!(
            src_large.using_full_map(),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"src_large.UsingFullMap()",
            170
        );
        // Assignments to empty.
        rt::scoped!(SmallMap<UnorderedMapI32I32>, dest_small = <SmallMap<UnorderedMapI32I32>>::new());
        dest_small.assign(src_small.p());
        expect_true!(
            small_map_equal(dest_small.p(), src_small.p()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"SmallMapEqual(dest_small, src_small)",
            175
        );
        expect_eq!(
            Ptr::to(&mut dest_small.using_full_map()),
            Ptr::to(&mut src_small.using_full_map()),
            bool,
            bool,
            c"dest_small.UsingFullMap()",
            c"src_small.UsingFullMap()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            176
        );
        rt::scoped!(SmallMap<UnorderedMapI32I32>, dest_large = <SmallMap<UnorderedMapI32I32>>::new());
        dest_large.assign(src_large.p());
        expect_true!(
            small_map_equal(dest_large.p(), src_large.p()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"SmallMapEqual(dest_large, src_large)",
            180
        );
        expect_eq!(
            Ptr::to(&mut dest_large.using_full_map()),
            Ptr::to(&mut src_large.using_full_map()),
            bool,
            bool,
            c"dest_large.UsingFullMap()",
            c"src_large.UsingFullMap()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            181
        );
        // Assignments which assign from full to small, and vice versa.
        dest_small.assign(src_large.p());
        expect_true!(
            small_map_equal(dest_small.p(), src_large.p()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"SmallMapEqual(dest_small, src_large)",
            185
        );
        expect_eq!(
            Ptr::to(&mut dest_small.using_full_map()),
            Ptr::to(&mut src_large.using_full_map()),
            bool,
            bool,
            c"dest_small.UsingFullMap()",
            c"src_large.UsingFullMap()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            186
        );
        dest_large.assign(src_small.p());
        expect_true!(
            small_map_equal(dest_large.p(), src_small.p()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"SmallMapEqual(dest_large, src_small)",
            189
        );
        expect_eq!(
            Ptr::to(&mut dest_large.using_full_map()),
            Ptr::to(&mut src_small.using_full_map()),
            bool,
            bool,
            c"dest_large.UsingFullMap()",
            c"src_small.UsingFullMap()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            190
        );
        // Double check that small_map_equal works:
        *dest_large.index(Ptr::to(&mut 42)).m() = 666;
        expect_false_2!(
            small_map_equal(dest_large.p(), src_small.p()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"SmallMapEqual(dest_large, src_small)",
            194
        );
    }
}

pub static SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_assignment_operator_test_test_info() {
    *SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AssignmentOperator".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    155,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                155,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                155,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestAssignmentOperatorTest>(
                    TestFactoryImpl::<SmallMapTestAssignmentOperatorTest>::new_small_map_test_assignment_operator_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestAssignmentOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestAssignmentOperatorTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub delete: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub set_up: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub tear_down: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub test_body: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub setup: unsafe fn(*mut SmallMapTestAssignmentOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestAssignmentOperatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestAssignmentOperatorTestVtable {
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
pub struct SmallMapTestInsertTest {
    pub base: Test,
}

rt::derives!(SmallMapTestInsertTest, base: Test);

impl SmallMapTestInsertTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMap<UnorderedMapI32I32>, sm = <SmallMap<UnorderedMapI32I32>>::new());
        // loop through the transition from small map to map.
        let mut i: i32 = 1;
        while i <= 10 {
            {
                // insert an element
                let ret_ = pair::<SmallMapIteratorI32Pair, bool>::new_small_map_iterator();
                ret_.assign_move(Ptr::to(&mut sm.insert(Ptr::to(&mut pair::from_pair_2(make_pair::<
                    Ptr<i32>,
                    i32,
                    _,
                    i32,
                    i32,
                    i32,
                >(
                    i, 100i32.wrapping_mul(i)
                ))))));
                expect_true!(ret_.second, c"../../test/unittests/base/smallmap-unittest.cc", c"ret.second", 205);
                expect_true!(
                    ret_.first.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(sm.find_mut(i.p())),
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    c"ret.first == sm.find(i)",
                    206
                );
                expect_eq!(
                    ret_.first.arrow().first.p(),
                    i.p(),
                    i32,
                    i32,
                    c"ret.first->first",
                    c"i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    207
                );
                expect_eq!(
                    ret_.first.arrow().second.p(),
                    Ptr::to(&mut 100i32.wrapping_mul(i)),
                    i32,
                    i32,
                    c"ret.first->second",
                    c"100 * i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    208
                );
                // try to insert it again with different value, fails, but we still get an
                // iterator back with the original value.
                ret_.assign_move(Ptr::to(&mut sm.insert(Ptr::to(&mut pair::from_pair_2(make_pair::<
                    Ptr<i32>,
                    i32,
                    _,
                    _,
                    i32,
                    i32,
                >(
                    i, i.wrapping_neg()
                ))))));
                expect_false!(ret_.second, c"../../test/unittests/base/smallmap-unittest.cc", c"ret.second", 213);
                expect_true!(
                    ret_.first.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(sm.find_mut(i.p())),
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    c"ret.first == sm.find(i)",
                    214
                );
                expect_eq!(
                    ret_.first.arrow().first.p(),
                    i.p(),
                    i32,
                    i32,
                    c"ret.first->first",
                    c"i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    215
                );
                expect_eq!(
                    ret_.first.arrow().second.p(),
                    Ptr::to(&mut 100i32.wrapping_mul(i)),
                    i32,
                    i32,
                    c"ret.first->second",
                    c"100 * i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    216
                );
                // check the state of the map.
                let mut j: i32 = 1;
                while j <= i {
                    {
                        let it = sm.find_mut(j.p());
                        expect_true!(
                            !it.eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(sm.end_mut()),
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            c"it != sm.end()",
                            221
                        );
                        expect_eq!(
                            it.arrow().first.p(),
                            j.p(),
                            i32,
                            i32,
                            c"it->first",
                            c"j",
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            222
                        );
                        expect_eq_2!(
                            it.arrow().second.p(),
                            Ptr::to(&mut j.wrapping_mul(100)),
                            i32,
                            i32,
                            c"it->second",
                            c"j * 100",
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            223
                        );
                    }
                    j = j.wrapping_add(1);
                }
                expect_eq!(
                    Ptr::to(&mut sm.size()),
                    Ptr::to(&mut (i as usize)),
                    usize,
                    usize,
                    c"sm.size()",
                    c"static_cast<size_t>(i)",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    225
                );
                expect_false_2!(sm.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"sm.empty()", 226);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static SMALL_MAP_TEST_INSERT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_insert_test_test_info() {
    *SMALL_MAP_TEST_INSERT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Insert".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    197,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                197,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                197,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestInsertTest>(TestFactoryImpl::<
                    SmallMapTestInsertTest,
                >::new_small_map_test_insert_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestInsertTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_INSERT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestInsertTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestInsertTest),
    pub delete: unsafe fn(*mut SmallMapTestInsertTest),
    pub set_up: unsafe fn(*mut SmallMapTestInsertTest),
    pub tear_down: unsafe fn(*mut SmallMapTestInsertTest),
    pub test_body: unsafe fn(*mut SmallMapTestInsertTest),
    pub setup: unsafe fn(*mut SmallMapTestInsertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_INSERT_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestInsertTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallMapTestInsertTestVtable {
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
pub struct SmallMapTestInsertRangeTest {
    pub base: Test,
}

rt::derives!(SmallMapTestInsertRangeTest, base: Test);

impl SmallMapTestInsertRangeTest {
    pub unsafe fn test_body(&self) {
        // loop through the transition from small map to map.
        let mut elements: i32 = 0;
        while elements <= 10 {
            {
                rt::scoped!(UnorderedMapI32I32, normal_map = UnorderedMapI32I32::new());
                let mut i: i32 = 1;
                while i <= elements {
                    normal_map.insert_value_2(Ptr::to(&mut make_pair::<Ptr<i32>, i32, _, i32, i32, i32>(
                        i,
                        100i32.wrapping_mul(i),
                    )));
                    i = i.wrapping_add(1);
                }
                rt::scoped!(SmallMap<UnorderedMapI32I32>, sm = <SmallMap<UnorderedMapI32I32>>::new());
                sm.insert_hash_value_type(normal_map.begin_mut(), normal_map.end_mut());
                expect_eq!(
                    Ptr::to(&mut normal_map.size()),
                    Ptr::to(&mut sm.size()),
                    usize,
                    usize,
                    c"normal_map.size()",
                    c"sm.size()",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    240
                );
                let mut i: i32 = 1;
                while i <= elements {
                    {
                        expect_true!(
                            !sm.find_mut(i.p()).eq::<__hash_iterator<Ptr<HashNodeI32I32HashValueType>>>(sm.end_mut()),
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            c"sm.find(i) != sm.end()",
                            242
                        );
                        expect_eq!(
                            sm.find_mut(i.p()).arrow().first.p(),
                            i.p(),
                            i32,
                            i32,
                            c"sm.find(i)->first",
                            c"i",
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            243
                        );
                        expect_eq_2!(
                            sm.find_mut(i.p()).arrow().second.p(),
                            Ptr::to(&mut 100i32.wrapping_mul(i)),
                            i32,
                            i32,
                            c"sm.find(i)->second",
                            c"100 * i",
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            244
                        );
                    }
                    i = i.wrapping_add(1);
                }
            }
            elements += 1;
        }
    }
}

pub static SMALL_MAP_TEST_INSERT_RANGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_insert_range_test_test_info() {
    *SMALL_MAP_TEST_INSERT_RANGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertRange".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    230,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                230,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                230,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestInsertRangeTest>(
                    TestFactoryImpl::<SmallMapTestInsertRangeTest>::new_small_map_test_insert_range_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestInsertRangeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_INSERT_RANGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestInsertRangeTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub delete: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub set_up: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub tear_down: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub test_body: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub setup: unsafe fn(*mut SmallMapTestInsertRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_INSERT_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestInsertRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallMapTestInsertRangeTestVtable {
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
pub struct SmallMapTestEraseTest {
    pub base: Test,
}

rt::derives!(SmallMapTestEraseTest, base: Test);

impl SmallMapTestEraseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(m = SmallMapI32String::construct());
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"monday".p(), rt::zeroed!(allocator<i8>))).0)).m() = 1;
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"tuesday".p(), rt::zeroed!(allocator<i8>))).0)).m() = 2;
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"wednesday".p(), rt::zeroed!(allocator<i8>))).0)).m() = 3;
        expect_eq!(
            m.index(Ptr::to(&mut rt::scoped(string::with_value(c"monday".p(), rt::zeroed!(allocator<i8>))).0)),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"m[\"monday\"]",
            c"1",
            c"../../test/unittests/base/smallmap-unittest.cc",
            257
        );
        expect_eq!(
            m.index(Ptr::to(&mut rt::scoped(string::with_value(c"tuesday".p(), rt::zeroed!(allocator<i8>))).0)),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[\"tuesday\"]",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            258
        );
        expect_eq!(
            m.index(Ptr::to(&mut rt::scoped(string::with_value(c"wednesday".p(), rt::zeroed!(allocator<i8>))).0)),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"m[\"wednesday\"]",
            c"3",
            c"../../test/unittests/base/smallmap-unittest.cc",
            259
        );
        expect_eq!(
            Ptr::to(
                &mut m
                    .count(Ptr::to(&mut rt::scoped(string::with_value(c"tuesday".p(), rt::zeroed!(allocator<i8>))).0))
            ),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.count(\"tuesday\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            260
        );
        expect_false!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 261);
        let mut iter = m.begin_mut();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            264
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 7], ()>(c"iter->first".p(), c"\"monday\"".p(), iter.arrow().first.p(), Ptr::new(rt::literal(b"monday\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".p(),
                        265,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"iter->second",
            c"1",
            c"../../test/unittests/base/smallmap-unittest.cc",
            266
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            268
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 8], ()>(c"iter->first".p(), c"\"tuesday\"".p(), iter.arrow().first.p(), Ptr::new(rt::literal(b"tuesday\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".p(),
                        269,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"iter->second",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            270
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            272
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 10], ()>(c"iter->first".p(), c"\"wednesday\"".p(), iter.arrow().first.p(), Ptr::new(rt::literal(b"wednesday\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".p(),
                        273,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"iter->second",
            c"3",
            c"../../test/unittests/base/smallmap-unittest.cc",
            274
        );
        iter.inc();
        expect_true!(
            iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter == m.end()",
            276
        );
        expect_eq!(
            Ptr::to(&mut m.erase_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"tuesday".p(), rt::zeroed!(allocator<i8>))).0
            ))),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.erase(\"tuesday\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            278
        );
        expect_eq!(
            m.index(Ptr::to(&mut rt::scoped(string::with_value(c"monday".p(), rt::zeroed!(allocator<i8>))).0)),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"m[\"monday\"]",
            c"1",
            c"../../test/unittests/base/smallmap-unittest.cc",
            280
        );
        expect_eq!(
            m.index(Ptr::to(&mut rt::scoped(string::with_value(c"wednesday".p(), rt::zeroed!(allocator<i8>))).0)),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"m[\"wednesday\"]",
            c"3",
            c"../../test/unittests/base/smallmap-unittest.cc",
            281
        );
        expect_eq!(
            Ptr::to(
                &mut m
                    .count(Ptr::to(&mut rt::scoped(string::with_value(c"tuesday".p(), rt::zeroed!(allocator<i8>))).0))
            ),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.count(\"tuesday\")",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            282
        );
        expect_eq!(
            Ptr::to(&mut m.erase_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"tuesday".p(), rt::zeroed!(allocator<i8>))).0
            ))),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.erase(\"tuesday\")",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            283
        );
        iter = m.begin_mut();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            286
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 7], ()>(c"iter->first".p(), c"\"monday\"".p(), iter.arrow().first.p(), Ptr::new(rt::literal(b"monday\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".p(),
                        287,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"iter->second",
            c"1",
            c"../../test/unittests/base/smallmap-unittest.cc",
            288
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            290
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 10], ()>(c"iter->first".p(), c"\"wednesday\"".p(), iter.arrow().first.p(), Ptr::new(rt::literal(b"wednesday\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".p(),
                        291,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"iter->second",
            c"3",
            c"../../test/unittests/base/smallmap-unittest.cc",
            292
        );
        iter.inc();
        expect_true!(
            iter.eq::<__hash_iterator<Ptr<HashNodeI32String>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter == m.end()",
            294
        );
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"thursday".p(), rt::zeroed!(allocator<i8>))).0)).m() = 4;
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"friday".p(), rt::zeroed!(allocator<i8>))).0)).m() = 5;
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"m.size()",
            c"4u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            298
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 299);
        expect_false!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 300);
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"saturday".p(), rt::zeroed!(allocator<i8>))).0)).m() = 6;
        expect_true!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 303);
        expect_eq!(
            Ptr::to(
                &mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"friday".p(), rt::zeroed!(allocator<i8>))).0))
            ),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.count(\"friday\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            305
        );
        expect_eq!(
            Ptr::to(&mut m.erase_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"friday".p(), rt::zeroed!(allocator<i8>))).0
            ))),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.erase(\"friday\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            306
        );
        expect_true!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 307);
        expect_eq!(
            Ptr::to(
                &mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"friday".p(), rt::zeroed!(allocator<i8>))).0))
            ),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.count(\"friday\")",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            308
        );
        expect_eq!(
            Ptr::to(&mut m.erase_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"friday".p(), rt::zeroed!(allocator<i8>))).0
            ))),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.erase(\"friday\")",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            309
        );
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 4),
            usize,
            u32,
            c"m.size()",
            c"4u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            311
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 312);
        expect_eq!(
            Ptr::to(&mut m.erase_string(Ptr::to(
                &mut rt::scoped(string::with_value(c"monday".p(), rt::zeroed!(allocator<i8>))).0
            ))),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.erase(\"monday\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            313
        );
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"m.size()",
            c"3u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            314
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 315);
        m.clear();
        expect_false!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 318);
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.size()",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            319
        );
        expect_true_2!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 320);
    }
}

pub static SMALL_MAP_TEST_ERASE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_erase_test_test_info() {
    *SMALL_MAP_TEST_ERASE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Erase".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    249,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                249,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                249,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestEraseTest>(TestFactoryImpl::<
                    SmallMapTestEraseTest,
                >::new_small_map_test_erase_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestEraseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_ERASE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEraseTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestEraseTest),
    pub delete: unsafe fn(*mut SmallMapTestEraseTest),
    pub set_up: unsafe fn(*mut SmallMapTestEraseTest),
    pub tear_down: unsafe fn(*mut SmallMapTestEraseTest),
    pub test_body: unsafe fn(*mut SmallMapTestEraseTest),
    pub setup: unsafe fn(*mut SmallMapTestEraseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_ERASE_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestEraseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallMapTestEraseTestVtable {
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
pub struct SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest {
    pub base: Test,
}

rt::derives!(SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest, base: Test);

impl SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest {
    pub unsafe fn test_body(&self) {
        rt::object!(m = SmallMapI32String::construct());
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"a".p(), rt::zeroed!(allocator<i8>))).0)).m() = 0;
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"b".p(), rt::zeroed!(allocator<i8>))).0)).m() = 1;
        *m.index(Ptr::to(&mut rt::scoped(string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))).0)).m() = 2;
        // Erase first item.
        let mut following_iter = m.erase(Ptr::to(&mut m.begin_mut()));
        expect_eq!(
            Ptr::to(&mut m.begin_mut()),
            following_iter.p(),
            SmallMapIteratorI8,
            SmallMapIteratorI8,
            c"m.begin()",
            c"following_iter",
            c"../../test/unittests/base/smallmap-unittest.cc",
            333
        );
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"2u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            334
        );
        expect_eq!(
            Ptr::to(&mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"a".p(), rt::zeroed!(allocator<i8>))).0))),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.count(\"a\")",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            335
        );
        expect_eq!(
            Ptr::to(&mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"b".p(), rt::zeroed!(allocator<i8>))).0))),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.count(\"b\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            336
        );
        expect_eq!(
            Ptr::to(&mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))).0))),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.count(\"c\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            337
        );
        // Iterate to last item and erase it.
        following_iter.inc();
        following_iter = m.erase(following_iter.p());
        assert_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"1u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            342
        );
        expect_eq!(
            Ptr::to(&mut m.end_mut()),
            following_iter.p(),
            SmallMapIteratorI8,
            SmallMapIteratorI8,
            c"m.end()",
            c"following_iter",
            c"../../test/unittests/base/smallmap-unittest.cc",
            343
        );
        expect_eq!(
            Ptr::to(&mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"b".p(), rt::zeroed!(allocator<i8>))).0))),
            Ptr::to(&mut 0),
            usize,
            u32,
            c"m.count(\"b\")",
            c"0u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            344
        );
        expect_eq!(
            Ptr::to(&mut m.count(Ptr::to(&mut rt::scoped(string::with_value(c"c".p(), rt::zeroed!(allocator<i8>))).0))),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.count(\"c\")",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            345
        );
        // Erase remaining item.
        following_iter = m.erase(Ptr::to(&mut m.begin_mut()));
        expect_true!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 349);
        expect_eq_2!(
            Ptr::to(&mut m.end_mut()),
            following_iter.p(),
            SmallMapIteratorI8,
            SmallMapIteratorI8,
            c"m.end()",
            c"following_iter",
            c"../../test/unittests/base/smallmap-unittest.cc",
            350
        );
    }
}

pub static SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_small_map_test_erase_returns_iterator_following_removed_element_test_test_info() {
    *SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"EraseReturnsIteratorFollowingRemovedElement".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/smallmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 323)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 323), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 323), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestEraseReturnsIteratorFollowingRemovedElementTest>(TestFactoryImpl::<SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest>::new_small_map_test_erase_returns_iterator_following_removed_element_test())).0).release().cast())
    };
}

impl SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEraseReturnsIteratorFollowingRemovedElementTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub delete: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub set_up: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub tear_down: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub test_body: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub setup: unsafe fn(
        *mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestEraseReturnsIteratorFollowingRemovedElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestEraseReturnsIteratorFollowingRemovedElementTestVtable {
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
pub struct SmallMapTestNonHashMapTest {
    pub base: Test,
}

rt::derives!(SmallMapTestNonHashMapTest, base: Test);

impl SmallMapTestNonHashMapTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMapMap<equal_to<i32>>, m = <SmallMapMap<equal_to<i32>>>::new());
        expect_true!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 355);
        *m.index(Ptr::to(&mut 9)).m() = 2;
        *m.index(Ptr::to(&mut 0)).m() = 5;
        expect_eq!(
            m.index(Ptr::to(&mut 9)),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[9]",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            360
        );
        expect_eq!(
            m.index(Ptr::to(&mut 0)),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"m[0]",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            361
        );
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"m.size()",
            c"2u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            362
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 363);
        expect_false!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 364);
        let mut iter = m.begin_mut();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            367
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 9),
            i32,
            i32,
            c"iter->first",
            c"9",
            c"../../test/unittests/base/smallmap-unittest.cc",
            368
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"iter->second",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            369
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            371
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iter->first",
            c"0",
            c"../../test/unittests/base/smallmap-unittest.cc",
            372
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"iter->second",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            373
        );
        iter.inc();
        expect_true!(
            iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter == m.end()",
            375
        );
        iter.dec();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            377
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iter->first",
            c"0",
            c"../../test/unittests/base/smallmap-unittest.cc",
            378
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"iter->second",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            379
        );
        *m.index(Ptr::to(&mut 8)).m() = 23;
        *m.index(Ptr::to(&mut 1234)).m() = 90;
        *m.index(Ptr::to(&mut -5)).m() = 6;
        expect_eq!(
            m.index(Ptr::to(&mut 9)),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[9]",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            385
        );
        expect_eq!(
            m.index(Ptr::to(&mut 0)),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"m[0]",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            386
        );
        expect_eq!(
            m.index(Ptr::to(&mut 1234)),
            Ptr::to(&mut 90),
            i32,
            i32,
            c"m[1234]",
            c"90",
            c"../../test/unittests/base/smallmap-unittest.cc",
            387
        );
        expect_eq!(
            m.index(Ptr::to(&mut 8)),
            Ptr::to(&mut 23),
            i32,
            i32,
            c"m[8]",
            c"23",
            c"../../test/unittests/base/smallmap-unittest.cc",
            388
        );
        expect_eq!(
            m.index(Ptr::to(&mut -5)),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"m[-5]",
            c"6",
            c"../../test/unittests/base/smallmap-unittest.cc",
            389
        );
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 5),
            usize,
            u32,
            c"m.size()",
            c"5u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            390
        );
        expect_false!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 391);
        expect_true!(m.using_full_map(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.UsingFullMap()", 392);
        iter = m.begin_mut();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            395
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut -5),
            i32,
            i32,
            c"iter->first",
            c"-5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            396
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"iter->second",
            c"6",
            c"../../test/unittests/base/smallmap-unittest.cc",
            397
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            399
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iter->first",
            c"0",
            c"../../test/unittests/base/smallmap-unittest.cc",
            400
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"iter->second",
            c"5",
            c"../../test/unittests/base/smallmap-unittest.cc",
            401
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            403
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 8),
            i32,
            i32,
            c"iter->first",
            c"8",
            c"../../test/unittests/base/smallmap-unittest.cc",
            404
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 23),
            i32,
            i32,
            c"iter->second",
            c"23",
            c"../../test/unittests/base/smallmap-unittest.cc",
            405
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            407
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 9),
            i32,
            i32,
            c"iter->first",
            c"9",
            c"../../test/unittests/base/smallmap-unittest.cc",
            408
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"iter->second",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            409
        );
        iter.inc();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            411
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 1234),
            i32,
            i32,
            c"iter->first",
            c"1234",
            c"../../test/unittests/base/smallmap-unittest.cc",
            412
        );
        expect_eq!(
            iter.arrow().second.p(),
            Ptr::to(&mut 90),
            i32,
            i32,
            c"iter->second",
            c"90",
            c"../../test/unittests/base/smallmap-unittest.cc",
            413
        );
        iter.inc();
        expect_true!(
            iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter == m.end()",
            415
        );
        iter.dec();
        assert_true!(
            !iter.eq::<__tree_iterator<__value_type<i32, i32>, Ptr<TreeNodeI32I32ValueType>>>(m.end_mut()),
            c"../../test/unittests/base/smallmap-unittest.cc",
            c"iter != m.end()",
            417
        );
        expect_eq!(
            iter.arrow().first.p(),
            Ptr::to(&mut 1234),
            i32,
            i32,
            c"iter->first",
            c"1234",
            c"../../test/unittests/base/smallmap-unittest.cc",
            418
        );
        expect_eq_2!(
            iter.arrow().second.p(),
            Ptr::to(&mut 90),
            i32,
            i32,
            c"iter->second",
            c"90",
            c"../../test/unittests/base/smallmap-unittest.cc",
            419
        );
    }
}

pub static SMALL_MAP_TEST_NON_HASH_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_non_hash_map_test_test_info() {
    *SMALL_MAP_TEST_NON_HASH_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"NonHashMap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    353,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                353,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                353,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestNonHashMapTest>(
                    TestFactoryImpl::<SmallMapTestNonHashMapTest>::new_small_map_test_non_hash_map_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestNonHashMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_NON_HASH_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestNonHashMapTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub delete: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub set_up: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub tear_down: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub test_body: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub setup: unsafe fn(*mut SmallMapTestNonHashMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_NON_HASH_MAP_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestNonHashMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallMapTestNonHashMapTestVtable {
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
pub struct SmallMapTestDefaultEqualKeyWorksTest {
    pub base: Test,
}

rt::derives!(SmallMapTestDefaultEqualKeyWorksTest, base: Test);

impl SmallMapTestDefaultEqualKeyWorksTest {
    pub unsafe fn test_body(&self) {
        // If these tests compile, they pass. The EXPECT calls are only there to avoid
        // unused variable warnings.
        rt::scoped!(SmallMap<UnorderedMapI32I32>, hm = <SmallMap<UnorderedMapI32I32>>::new());
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut hm.size()),
            u32,
            usize,
            c"0u",
            c"hm.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            426
        );
        rt::scoped!(SmallMapMap<select_equal_key_equal_key>, m = <SmallMapMap<select_equal_key_equal_key>>::new());
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"0u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            428
        );
    }
}

pub static SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_default_equal_key_works_test_test_info() {
    *SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"DefaultEqualKeyWorks".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/smallmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 422)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 422), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 422), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestDefaultEqualKeyWorksTest>(TestFactoryImpl::<SmallMapTestDefaultEqualKeyWorksTest>::new_small_map_test_default_equal_key_works_test())).0).release().cast())
    };
}

impl SmallMapTestDefaultEqualKeyWorksTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestDefaultEqualKeyWorksTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub delete: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub set_up: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub tear_down: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub test_body: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub setup: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestDefaultEqualKeyWorksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestDefaultEqualKeyWorksTestVtable {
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
pub struct unordered_map_add_item {
    pub base: UnorderedMapI32I32,
}

rt::derives!(unordered_map_add_item, base: UnorderedMapI32I32);

impl unordered_map_add_item {
    #[inline]
    pub unsafe fn destroy(&self) { UnorderedMapI32I32::destroy_2(self); }

    #[inline]
    pub unsafe fn construct(&self, item: Ptr<pair<i32, i32>>) {
        *self.p().cast::<UnorderedMapI32I32>().m() = UnorderedMapI32I32::new();
        self.insert_value_i32(item);
    }
}

pub unsafe fn init_map(map_ctor: Ptr<unordered_map_add_item>) {
    map_ctor.construct(Ptr::to(&mut make_pair::<i32, i32, _, _, i32, i32>(0, 0)));
}

pub unsafe fn init_map_plain(p0: *mut unordered_map_add_item) { init_map(Ptr::new(p0)) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_add_item_initializer {
    pub item: i32,
}

impl unordered_map_add_item_initializer {
    #[inline]
    pub unsafe fn new(item_to_add: i32) -> Self { Self { item: item_to_add } }

    #[inline]
    pub unsafe fn call(&self, map_ctor: Ptr<unordered_map_add_item>) {
        map_ctor.construct(Ptr::to(&mut make_pair_3(self.item, self.item)));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionPointerTest {
    pub base: Test,
}

rt::derives!(SmallMapTestSubclassInitializationWithFunctionPointerTest, base: Test);

impl SmallMapTestSubclassInitializationWithFunctionPointerTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMapFn, m = SmallMapFn::with_functor(Some(init_map_plain)));
        expect_true!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 464);
        *m.index(Ptr::to(&mut 1)).m() = 1;
        *m.index(Ptr::to(&mut 2)).m() = 2;
        *m.index(Ptr::to(&mut 3)).m() = 3;
        *m.index(Ptr::to(&mut 4)).m() = 4;
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"4u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            471
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut m.count(Ptr::to(&mut 0))),
            u32,
            usize,
            c"0u",
            c"m.count(0)",
            c"../../test/unittests/base/smallmap-unittest.cc",
            472
        );
        *m.index(Ptr::to(&mut 5)).m() = 5;
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"6u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            475
        );
        // Our function adds an extra item when we convert to a map.
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut m.count(Ptr::to(&mut 0))),
            u32,
            usize,
            c"1u",
            c"m.count(0)",
            c"../../test/unittests/base/smallmap-unittest.cc",
            477
        );
    }
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_small_map_test_subclass_initialization_with_function_pointer_test_test_info() {
    *SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassInitializationWithFunctionPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/smallmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 459)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 459), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 459), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestSubclassInitializationWithFunctionPointerTest>(TestFactoryImpl::<SmallMapTestSubclassInitializationWithFunctionPointerTest>::new_small_map_test_subclass_initialization_with_function_pointer_test())).0).release().cast())
    };
}

impl SmallMapTestSubclassInitializationWithFunctionPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionPointerTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub delete: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub set_up: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub tear_down: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub test_body: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub setup:
        unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestSubclassInitializationWithFunctionPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestSubclassInitializationWithFunctionPointerTestVtable {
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
pub struct SmallMapTestSubclassInitializationWithFunctionObjectTest {
    pub base: Test,
}

rt::derives!(SmallMapTestSubclassInitializationWithFunctionObjectTest, base: Test);

impl SmallMapTestSubclassInitializationWithFunctionObjectTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            SmallMapUnorderedMapAddItemInitializer,
            m = SmallMapUnorderedMapAddItemInitializer::with_functor(unordered_map_add_item_initializer::new(-1))
        );
        expect_true!(m.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"m.empty()", 485);
        *m.index(Ptr::to(&mut 1)).m() = 1;
        *m.index(Ptr::to(&mut 2)).m() = 2;
        *m.index(Ptr::to(&mut 3)).m() = 3;
        *m.index(Ptr::to(&mut 4)).m() = 4;
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"4u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            492
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut m.count(Ptr::to(&mut -1))),
            u32,
            usize,
            c"0u",
            c"m.count(-1)",
            c"../../test/unittests/base/smallmap-unittest.cc",
            493
        );
        *m.index(Ptr::to(&mut 5)).m() = 5;
        expect_eq!(
            Ptr::to(&mut 6),
            Ptr::to(&mut m.size()),
            u32,
            usize,
            c"6u",
            c"m.size()",
            c"../../test/unittests/base/smallmap-unittest.cc",
            496
        );
        // Our functor adds an extra item when we convert to a map.
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut m.count(Ptr::to(&mut -1))),
            u32,
            usize,
            c"1u",
            c"m.count(-1)",
            c"../../test/unittests/base/smallmap-unittest.cc",
            498
        );
    }
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_small_map_test_subclass_initialization_with_function_object_test_test_info() {
    *SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubclassInitializationWithFunctionObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/smallmap-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 480)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 480), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/smallmap-unittest.cc".p(), 480), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestSubclassInitializationWithFunctionObjectTest>(TestFactoryImpl::<SmallMapTestSubclassInitializationWithFunctionObjectTest>::new_small_map_test_subclass_initialization_with_function_object_test())).0).release().cast())
    };
}

impl SmallMapTestSubclassInitializationWithFunctionObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionObjectTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub delete: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub set_up: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub tear_down: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub test_body: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub setup:
        unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestSubclassInitializationWithFunctionObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestSubclassInitializationWithFunctionObjectTestVtable {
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

/// This class acts as a basic implementation of a move-only type. The canonical
/// example of such a type is scoped_ptr/unique_ptr.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOnlyType<V> {
    pub value: V,
}

impl MoveOnlyType<i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0 } }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().value = other.value;
        other.m().value = 0;
        self.p()
    }
}

impl<V: Copy> MoveOnlyType<V> {
    #[inline]
    pub unsafe fn with_value(value: V) -> Self { Self { value } }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>)
    where
        Self: AssignMove,
    {
        <Self as AssignMove>::assign_move(self, other);
    }

    #[inline]
    pub unsafe fn value(&self) -> V { self.value }
}

impl MoveOnlyType<usize> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().value = other.value;
        other.m().value = 0;
        self.p()
    }
}

rt::forward!(MoveOnlyType<i32> as New: new() -> Self = Self::new);

pub trait AssignMove: Sized {
    unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>;
}

rt::forward!(MoveOnlyType<i32> as AssignMove: assign_move(&self, other: Ptr<MoveOnlyType<i32>>) -> Ptr<MoveOnlyType<i32>> = Self::assign_move);
rt::forward!(MoveOnlyType<usize> as AssignMove: assign_move(&self, other: Ptr<MoveOnlyType<usize>>) -> Ptr<MoveOnlyType<usize>> = Self::assign_move);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestMoveOnlyValueTypeTest {
    pub base: Test,
}

rt::derives!(SmallMapTestMoveOnlyValueTypeTest, base: Test);

impl SmallMapTestMoveOnlyValueTypeTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMapI32MoveOnlyType, m = SmallMapI32MoveOnlyType::new());
        let mut t = MoveOnlyType::<i32>::with_value(1);
        m.index(Ptr::to(&mut 0)).assign_move(t.p());
        let mut t_2 = MoveOnlyType::<i32>::with_value(2);
        m.index(Ptr::to(&mut 1)).assign_move(t_2.p());
        m.erase(Ptr::to(&mut m.begin_mut()));
        // SmallMap will move m[1] to an earlier index in the internal array.
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 1),
            usize,
            u32,
            c"m.size()",
            c"1u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            538
        );
        expect_eq!(
            Ptr::to(&mut m.index(Ptr::to(&mut 1)).value()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[1].value()",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            539
        );
        let mut t_3 = MoveOnlyType::<i32>::with_value(1);
        m.index(Ptr::to(&mut 0)).assign_move(t_3.p());
        // SmallMap must move the values from the array into the internal std::map.
        let mut t_4 = MoveOnlyType::<i32>::with_value(3);
        m.index(Ptr::to(&mut 2)).assign_move(t_4.p());
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 3),
            usize,
            u32,
            c"m.size()",
            c"3u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            545
        );
        expect_eq!(
            Ptr::to(&mut m.index(Ptr::to(&mut 0)).value()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"m[0].value()",
            c"1",
            c"../../test/unittests/base/smallmap-unittest.cc",
            546
        );
        expect_eq!(
            Ptr::to(&mut m.index(Ptr::to(&mut 1)).value()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[1].value()",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            547
        );
        expect_eq!(
            Ptr::to(&mut m.index(Ptr::to(&mut 2)).value()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"m[2].value()",
            c"3",
            c"../../test/unittests/base/smallmap-unittest.cc",
            548
        );
        m.erase(Ptr::to(&mut m.begin_mut()));
        // SmallMap should also let internal std::map erase with a move-only type.
        expect_eq!(
            Ptr::to(&mut m.size()),
            Ptr::to(&mut 2),
            usize,
            u32,
            c"m.size()",
            c"2u",
            c"../../test/unittests/base/smallmap-unittest.cc",
            553
        );
        expect_eq!(
            Ptr::to(&mut m.index(Ptr::to(&mut 1)).value()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"m[1].value()",
            c"2",
            c"../../test/unittests/base/smallmap-unittest.cc",
            554
        );
        expect_eq_2!(
            Ptr::to(&mut m.index(Ptr::to(&mut 2)).value()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"m[2].value()",
            c"3",
            c"../../test/unittests/base/smallmap-unittest.cc",
            555
        );
    }
}

pub static SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_move_only_value_type_test_test_info() {
    *SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveOnlyValueType".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    530,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                530,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                530,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestMoveOnlyValueTypeTest>(
                    TestFactoryImpl::<SmallMapTestMoveOnlyValueTypeTest>::new_small_map_test_move_only_value_type_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestMoveOnlyValueTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestMoveOnlyValueTypeTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub delete: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub set_up: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub tear_down: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub test_body: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub setup: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestMoveOnlyValueTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: SmallMapTestMoveOnlyValueTypeTestVtable {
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
pub struct SmallMapTestEmplaceTest {
    pub base: Test,
}

rt::derives!(SmallMapTestEmplaceTest, base: Test);

impl SmallMapTestEmplaceTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(SmallMapUsizeMoveOnlyType, sm = SmallMapUsizeMoveOnlyType::new());
        // loop through the transition from small map to map.
        let mut i: usize = 1;
        while i <= 10 {
            {
                // insert an element
                let ret_ = sm.emplace(i.p(), Ptr::to(&mut MoveOnlyType::<usize>::with_value(100usize.wrapping_mul(i))));
                expect_true!(ret_.second, c"../../test/unittests/base/smallmap-unittest.cc", c"ret.second", 565);
                expect_true!(
                    ret_.first.eq::<TreeIteratorUsizeMoveOnlyType>(sm.find(i.p())),
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    c"ret.first == sm.find(i)",
                    566
                );
                expect_eq!(
                    ret_.first.arrow().first.p(),
                    i.p(),
                    usize,
                    usize,
                    c"ret.first->first",
                    c"i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    567
                );
                expect_eq!(
                    Ptr::to(&mut ret_.first.arrow().second.value()),
                    Ptr::to(&mut 100usize.wrapping_mul(i)),
                    usize,
                    usize,
                    c"ret.first->second.value()",
                    c"100 * i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    568
                );
                // try to insert it again with different value, fails, but we still get an
                // iterator back with the original value.
                ret_.assign_move(Ptr::to(&mut sm.emplace(i.p(), Ptr::to(&mut MoveOnlyType::with_value(i)))));
                expect_false!(ret_.second, c"../../test/unittests/base/smallmap-unittest.cc", c"ret.second", 573);
                expect_true!(
                    ret_.first.eq::<TreeIteratorUsizeMoveOnlyType>(sm.find(i.p())),
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    c"ret.first == sm.find(i)",
                    574
                );
                expect_eq!(
                    ret_.first.arrow().first.p(),
                    i.p(),
                    usize,
                    usize,
                    c"ret.first->first",
                    c"i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    575
                );
                expect_eq!(
                    Ptr::to(&mut ret_.first.arrow().second.value()),
                    Ptr::to(&mut 100usize.wrapping_mul(i)),
                    usize,
                    usize,
                    c"ret.first->second.value()",
                    c"100 * i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    576
                );
                // check the state of the map.
                let mut j: usize = 1;
                while j <= i {
                    {
                        let it = sm.find(j.p());
                        expect_true!(
                            !it.eq::<TreeIteratorUsizeMoveOnlyType>(sm.end()),
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            c"it != sm.end()",
                            581
                        );
                        expect_eq!(
                            it.arrow().first.p(),
                            j.p(),
                            usize,
                            usize,
                            c"it->first",
                            c"j",
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            582
                        );
                        expect_eq_2!(
                            Ptr::to(&mut it.arrow().second.value()),
                            Ptr::to(&mut j.wrapping_mul(100)),
                            usize,
                            usize,
                            c"it->second.value()",
                            c"j * 100",
                            c"../../test/unittests/base/smallmap-unittest.cc",
                            583
                        );
                    }
                    j = j.wrapping_add(1);
                }
                expect_eq!(
                    Ptr::to(&mut sm.size()),
                    i.p(),
                    usize,
                    usize,
                    c"sm.size()",
                    c"i",
                    c"../../test/unittests/base/smallmap-unittest.cc",
                    585
                );
                expect_false_2!(sm.empty(), c"../../test/unittests/base/smallmap-unittest.cc", c"sm.empty()", 586);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static SMALL_MAP_TEST_EMPLACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_emplace_test_test_info() {
    *SMALL_MAP_TEST_EMPLACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"SmallMapTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Emplace".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/smallmap-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    558,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                558,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".p(),
                558,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrSmallMapTestEmplaceTest>(TestFactoryImpl::<
                    SmallMapTestEmplaceTest,
                >::new_small_map_test_emplace_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl SmallMapTestEmplaceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMALL_MAP_TEST_EMPLACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEmplaceTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub delete: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub set_up: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub tear_down: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub test_body: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub setup: unsafe fn(*mut SmallMapTestEmplaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_EMPLACE_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestEmplaceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SmallMapTestEmplaceTestVtable {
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
