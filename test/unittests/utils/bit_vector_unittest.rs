// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/bit-vector-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBitVectorTestBigBitVectorIteratorTest, UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest,
    UniquePtrBitVectorTestCopyFromTest, UniquePtrBitVectorTestIntersectTest,
    UniquePtrBitVectorTestMoveAssignInlineTest, UniquePtrBitVectorTestMoveAssignLargeTest,
    UniquePtrBitVectorTestMoveConstructorInlineTest, UniquePtrBitVectorTestMoveConstructorLargeTest,
    UniquePtrBitVectorTestResizeTest, UniquePtrBitVectorTestSmallBitVectorIteratorTest,
    UniquePtrBitVectorTestSmallBitVectorTest, UniquePtrBitVectorTestUnion2Test, UniquePtrBitVectorTestUnionTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator, BitVectorReverseIterator};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_false_2, expect_ne_4, expect_true, expect_true_2,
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
pub struct BitVectorTestSmallBitVectorTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestSmallBitVectorTest, base: TestWithZone);

impl BitVectorTestSmallBitVectorTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(15, self.zone()));
        (*v).add(1);
        expect_true!(v.contains(1), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(1)", 21);
        v.remove(0);
        expect_false!(v.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(0)", 23);
        (*v).add(0);
        (*v).add(1);
        rt::local!(w = BitVector::construct_with_length(15, self.zone()));
        (*w).add(1);
        v.intersect(w);
        expect_false!(v.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(0)", 29);
        expect_true_2!(v.contains(1), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(1)", 30);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmallBitVector".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    18,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                18,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                18,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestSmallBitVectorTest>(
                    TestFactoryImpl::<BitVectorTestSmallBitVectorTest>::new_bit_vector_test_small_bit_vector_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestSmallBitVectorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_SMALL_BIT_VECTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestSmallBitVectorTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub delete: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub set_up: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub tear_down: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub test_body: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub setup: unsafe fn(*mut BitVectorTestSmallBitVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_SMALL_BIT_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestSmallBitVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestSmallBitVectorTestVtable {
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
pub struct BitVectorTestSmallBitVectorIteratorTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestSmallBitVectorIteratorTest, base: TestWithZone);

impl BitVectorTestSmallBitVectorIteratorTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(64, self.zone()));
        (*v).add(27);
        (*v).add(30);
        (*v).add(31);
        (*v).add(33);
        let iter = v.begin();
        let end = v.end();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 41);
        expect_eq!(
            Ptr::to(&mut 27),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"27",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            42
        );
        iter.inc();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 44);
        expect_eq!(
            Ptr::to(&mut 30),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"30",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            45
        );
        iter.inc();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 47);
        expect_eq!(
            Ptr::to(&mut 31),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"31",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            48
        );
        iter.inc();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 50);
        expect_eq!(
            Ptr::to(&mut 33),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"33",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            51
        );
        iter.inc();
        expect_true!(iter.eq(end.base.p()), c"../../test/unittests/utils/bit-vector-unittest.cc", c"iter == end", 53);
        expect_false!(!iter.eq(end.base.p()), c"../../test/unittests/utils/bit-vector-unittest.cc", c"iter != end", 54);
        let riter = v.rbegin();
        let rend = v.rend();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 58);
        expect_eq!(
            Ptr::to(&mut 33),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"33",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            59
        );
        riter.inc();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 61);
        expect_eq!(
            Ptr::to(&mut 31),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"31",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            62
        );
        riter.inc();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 64);
        expect_eq!(
            Ptr::to(&mut 30),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"30",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            65
        );
        riter.inc();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 67);
        expect_eq!(
            Ptr::to(&mut 27),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"27",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            68
        );
        riter.inc();
        expect_true!(
            riter.eq(rend.base.p()),
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            c"riter == rend",
            70
        );
        expect_false_2!(
            !riter.eq(rend.base.p()),
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            c"riter != rend",
            71
        );
    }
}

pub static BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_small_bit_vector_iterator_test_test_info() {
    *BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmallBitVectorIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 33)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 33), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 33), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestSmallBitVectorIteratorTest>(TestFactoryImpl::<BitVectorTestSmallBitVectorIteratorTest>::new_bit_vector_test_small_bit_vector_iterator_test())).0).release().cast())
    };
}

impl BitVectorTestSmallBitVectorIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestSmallBitVectorIteratorTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub delete: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub set_up: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub tear_down: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub test_body: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub setup: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestSmallBitVectorIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestSmallBitVectorIteratorTestVtable {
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
pub struct BitVectorTestUnionTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestUnionTest, base: TestWithZone);

impl BitVectorTestUnionTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(15, self.zone()));
        (*v).add(0);
        rt::local!(w = BitVector::construct_with_length(15, self.zone()));
        (*w).add(1);
        v.union_(w);
        expect_true!(v.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(0)", 80);
        expect_true_2!(v.contains(1), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(1)", 81);
    }
}

pub static BIT_VECTOR_TEST_UNION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_union_test_test_info() {
    *BIT_VECTOR_TEST_UNION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Union".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    74,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                74,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                74,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestUnionTest>(TestFactoryImpl::<
                    BitVectorTestUnionTest,
                >::new_bit_vector_test_union_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestUnionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_UNION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestUnionTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestUnionTest),
    pub delete: unsafe fn(*mut BitVectorTestUnionTest),
    pub set_up: unsafe fn(*mut BitVectorTestUnionTest),
    pub tear_down: unsafe fn(*mut BitVectorTestUnionTest),
    pub test_body: unsafe fn(*mut BitVectorTestUnionTest),
    pub setup: unsafe fn(*mut BitVectorTestUnionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_UNION_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestUnionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitVectorTestUnionTestVtable {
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
pub struct BitVectorTestCopyFromTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestCopyFromTest, base: TestWithZone);

impl BitVectorTestCopyFromTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(15, self.zone()));
        (*v).add(0);
        rt::local!(w = BitVector::construct_with_length(15, self.zone()));
        w.copy_from(v);
        expect_true!(w.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"w.Contains(0)", 89);
        (*w).add(1);
        rt::local!(u = BitVector::construct_with_other(w, self.zone()));
        expect_true!(u.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"u.Contains(0)", 92);
        expect_true!(u.contains(1), c"../../test/unittests/utils/bit-vector-unittest.cc", c"u.Contains(1)", 93);
        v.union_(w);
        expect_true!(v.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(0)", 95);
        expect_true_2!(v.contains(1), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(1)", 96);
    }
}

pub static BIT_VECTOR_TEST_COPY_FROM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_copy_from_test_test_info() {
    *BIT_VECTOR_TEST_COPY_FROM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CopyFrom".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    84,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                84,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                84,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestCopyFromTest>(
                    TestFactoryImpl::<BitVectorTestCopyFromTest>::new_bit_vector_test_copy_from_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestCopyFromTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_COPY_FROM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestCopyFromTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub delete: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub set_up: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub tear_down: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub test_body: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub setup: unsafe fn(*mut BitVectorTestCopyFromTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_COPY_FROM_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestCopyFromTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitVectorTestCopyFromTestVtable {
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
pub struct BitVectorTestUnion2Test {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestUnion2Test, base: TestWithZone);

impl BitVectorTestUnion2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(35, self.zone()));
        (*v).add(0);
        rt::local!(w = BitVector::construct_with_length(35, self.zone()));
        (*w).add(33);
        v.union_(w);
        expect_true!(v.contains(0), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(0)", 105);
        expect_true_2!(v.contains(33), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(33)", 106);
    }
}

pub static BIT_VECTOR_TEST_UNION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_union2_test_test_info() {
    *BIT_VECTOR_TEST_UNION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Union2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    99,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                99,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                99,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestUnion2Test>(TestFactoryImpl::<
                    BitVectorTestUnion2Test,
                >::new_bit_vector_test_union2_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestUnion2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_UNION2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestUnion2TestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestUnion2Test),
    pub delete: unsafe fn(*mut BitVectorTestUnion2Test),
    pub set_up: unsafe fn(*mut BitVectorTestUnion2Test),
    pub tear_down: unsafe fn(*mut BitVectorTestUnion2Test),
    pub test_body: unsafe fn(*mut BitVectorTestUnion2Test),
    pub setup: unsafe fn(*mut BitVectorTestUnion2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_UNION2_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestUnion2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitVectorTestUnion2TestVtable {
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
pub struct BitVectorTestIntersectTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestIntersectTest, base: TestWithZone);

impl BitVectorTestIntersectTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(35, self.zone()));
        (*v).add(32);
        (*v).add(33);
        rt::local!(w = BitVector::construct_with_length(35, self.zone()));
        (*w).add(33);
        v.intersect(w);
        expect_false!(v.contains(32), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(32)", 116);
        expect_true!(v.contains(33), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(33)", 117);
        rt::local!(r = BitVector::construct_with_length(35, self.zone()));
        r.copy_from(v);
        expect_false!(r.contains(32), c"../../test/unittests/utils/bit-vector-unittest.cc", c"r.Contains(32)", 120);
        expect_true_2!(r.contains(33), c"../../test/unittests/utils/bit-vector-unittest.cc", c"r.Contains(33)", 121);
    }
}

pub static BIT_VECTOR_TEST_INTERSECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_intersect_test_test_info() {
    *BIT_VECTOR_TEST_INTERSECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Intersect".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    109,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                109,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                109,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestIntersectTest>(
                    TestFactoryImpl::<BitVectorTestIntersectTest>::new_bit_vector_test_intersect_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestIntersectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_INTERSECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestIntersectTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestIntersectTest),
    pub delete: unsafe fn(*mut BitVectorTestIntersectTest),
    pub set_up: unsafe fn(*mut BitVectorTestIntersectTest),
    pub tear_down: unsafe fn(*mut BitVectorTestIntersectTest),
    pub test_body: unsafe fn(*mut BitVectorTestIntersectTest),
    pub setup: unsafe fn(*mut BitVectorTestIntersectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_INTERSECT_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestIntersectTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitVectorTestIntersectTestVtable {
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
pub struct BitVectorTestResizeTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestResizeTest, base: TestWithZone);

impl BitVectorTestResizeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(35, self.zone()));
        (*v).add(32);
        (*v).add(33);
        expect_true!(v.contains(32), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(32)", 128);
        expect_true!(v.contains(33), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(33)", 129);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 130);
        expect_false!(v.contains(34), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(34)", 131);
        v.resize(50, self.zone());
        expect_true!(v.contains(32), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(32)", 133);
        expect_true!(v.contains(33), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(33)", 134);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 135);
        expect_false!(v.contains(34), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(34)", 136);
        expect_false!(v.contains(43), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(43)", 137);
        v.resize(300, self.zone());
        expect_true!(v.contains(32), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(32)", 139);
        expect_true!(v.contains(33), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(33)", 140);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 141);
        expect_false!(v.contains(34), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(34)", 142);
        expect_false!(v.contains(43), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(43)", 143);
        expect_false_2!(v.contains(243), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(243)", 144);
    }
}

pub static BIT_VECTOR_TEST_RESIZE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_resize_test_test_info() {
    *BIT_VECTOR_TEST_RESIZE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Resize".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    124,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                124,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                124,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestResizeTest>(TestFactoryImpl::<
                    BitVectorTestResizeTest,
                >::new_bit_vector_test_resize_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestResizeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_RESIZE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestResizeTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestResizeTest),
    pub delete: unsafe fn(*mut BitVectorTestResizeTest),
    pub set_up: unsafe fn(*mut BitVectorTestResizeTest),
    pub tear_down: unsafe fn(*mut BitVectorTestResizeTest),
    pub test_body: unsafe fn(*mut BitVectorTestResizeTest),
    pub setup: unsafe fn(*mut BitVectorTestResizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_RESIZE_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestResizeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BitVectorTestResizeTestVtable {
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
pub struct BitVectorTestBigBitVectorIteratorTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestBigBitVectorIteratorTest, base: TestWithZone);

impl BitVectorTestBigBitVectorIteratorTest {
    pub unsafe fn test_body(&self) {
        // Big BitVector with big and small entries.
        rt::local!(v = BitVector::construct_with_length(500, self.zone()));
        (*v).add(27);
        (*v).add(300);
        (*v).add(499);
        let mut iter = v.begin();
        let mut end = v.end();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 155);
        expect_eq!(
            Ptr::to(&mut 27),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"27",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            156
        );
        iter.inc();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 158);
        expect_eq!(
            Ptr::to(&mut 300),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"300",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            159
        );
        iter.inc();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 161);
        expect_eq!(
            Ptr::to(&mut 499),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"499",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            162
        );
        iter.inc();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_6::<BitVectorIterator>(c"iter".p(), c"end".p(), iter.p(), end.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                        164,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut riter = v.rbegin();
        let mut rend = v.rend();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 168);
        expect_eq!(
            Ptr::to(&mut 499),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"499",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            169
        );
        riter.inc();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 171);
        expect_eq!(
            Ptr::to(&mut 300),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"300",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            172
        );
        riter.inc();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 174);
        expect_eq!(
            Ptr::to(&mut 27),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"27",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            175
        );
        riter.inc();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_6::<BitVectorReverseIterator>(c"riter".p(), c"rend".p(), riter.p(), rend.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                        177,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Remove small entries, add another big one.
        v.resize(1000, self.zone());
        v.remove(27);
        v.remove(300);
        (*v).add(500);
        iter = v.begin();
        end = v.end();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 186);
        expect_eq!(
            Ptr::to(&mut 499),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"499",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            187
        );
        iter.inc();
        expect_ne_4!(iter.p(), end.p(), BitVectorIterator, c"iter", c"end", 189);
        expect_eq!(
            Ptr::to(&mut 500),
            Ptr::to(&mut iter.deref()),
            i32,
            i32,
            c"500",
            c"*iter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            190
        );
        iter.inc();
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_6::<BitVectorIterator>(c"iter".p(), c"end".p(), iter.p(), end.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                        192,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        riter = v.rbegin();
        rend = v.rend();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 196);
        expect_eq!(
            Ptr::to(&mut 500),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"500",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            197
        );
        riter.inc();
        expect_ne_4!(riter.p(), rend.p(), BitVectorReverseIterator, c"riter", c"rend", 199);
        expect_eq!(
            Ptr::to(&mut 499),
            Ptr::to(&mut riter.deref()),
            i32,
            i32,
            c"499",
            c"*riter",
            c"../../test/unittests/utils/bit-vector-unittest.cc",
            200
        );
        riter.inc();
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_6::<BitVectorReverseIterator>(c"riter".p(), c"rend".p(), riter.p(), rend.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                    202,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_big_bit_vector_iterator_test_test_info() {
    *BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BigBitVectorIterator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 147), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestBigBitVectorIteratorTest>(TestFactoryImpl::<BitVectorTestBigBitVectorIteratorTest>::new_bit_vector_test_big_bit_vector_iterator_test())).0).release().cast())
    };
}

impl BitVectorTestBigBitVectorIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestBigBitVectorIteratorTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub delete: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub set_up: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub tear_down: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub test_body: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub setup: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestBigBitVectorIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestBigBitVectorIteratorTestVtable {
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
pub struct BitVectorTestMoveConstructorInlineTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestMoveConstructorInlineTest, base: TestWithZone);

impl BitVectorTestMoveConstructorInlineTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(30, self.zone()));
        (*v).add(12);
        (*v).add(29);
        expect_true!(v.contains(12), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(12)", 209);
        expect_true!(v.contains(29), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(29)", 210);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 211);
        expect_false!(v.contains(28), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(28)", 212);
        rt::local!(a = BitVector::construct_move(v));
        expect_true!(a.contains(12), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(12)", 214);
        expect_true!(a.contains(29), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(29)", 215);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 216);
        expect_false!(a.contains(28), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(28)", 217);
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t, BitVector);
            v.assign_move({
                t.construct_with_length(31, self.zone());
                t
            });
        }
        (*v).add(22);
        (*v).add(28);
        expect_true!(a.contains(12), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(12)", 224);
        expect_true!(a.contains(29), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(29)", 225);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 226);
        expect_false_2!(a.contains(28), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(28)", 227);
    }
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_constructor_inline_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveConstructorInline".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 205), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestMoveConstructorInlineTest>(TestFactoryImpl::<BitVectorTestMoveConstructorInlineTest>::new_bit_vector_test_move_constructor_inline_test())).0).release().cast())
    };
}

impl BitVectorTestMoveConstructorInlineTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveConstructorInlineTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveConstructorInlineTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestMoveConstructorInlineTestVtable {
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
pub struct BitVectorTestMoveAssignInlineTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestMoveAssignInlineTest, base: TestWithZone);

impl BitVectorTestMoveAssignInlineTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(30, self.zone()));
        (*v).add(12);
        (*v).add(29);
        expect_true!(v.contains(12), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(12)", 234);
        expect_true!(v.contains(29), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(29)", 235);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 236);
        expect_false!(v.contains(28), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(28)", 237);
        rt::local!(a = BitVector::construct());
        a.assign_move(v);
        expect_true!(a.contains(12), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(12)", 240);
        expect_true!(a.contains(29), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(29)", 241);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 242);
        expect_false!(a.contains(28), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(28)", 243);
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t, BitVector);
            v.assign_move({
                t.construct_with_length(31, self.zone());
                t
            });
        }
        (*v).add(22);
        (*v).add(28);
        expect_true!(a.contains(12), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(12)", 250);
        expect_true!(a.contains(29), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(29)", 251);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 252);
        expect_false_2!(a.contains(28), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(28)", 253);
    }
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_assign_inline_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveAssignInline".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    230,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                230,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                230,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestMoveAssignInlineTest>(
                    TestFactoryImpl::<BitVectorTestMoveAssignInlineTest>::new_bit_vector_test_move_assign_inline_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestMoveAssignInlineTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveAssignInlineTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveAssignInlineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveAssignInlineTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestMoveAssignInlineTestVtable {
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
pub struct BitVectorTestMoveConstructorLargeTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestMoveConstructorLargeTest, base: TestWithZone);

impl BitVectorTestMoveConstructorLargeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(200, self.zone()));
        (*v).add(31);
        (*v).add(133);
        expect_true!(v.contains(31), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(31)", 260);
        expect_true!(v.contains(133), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(133)", 261);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 262);
        expect_false!(v.contains(134), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(134)", 263);
        rt::local!(a = BitVector::construct_move(v));
        expect_true!(a.contains(31), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(31)", 265);
        expect_true!(a.contains(133), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(133)", 266);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 267);
        expect_false!(a.contains(134), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(134)", 268);
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t, BitVector);
            v.assign_move({
                t.construct_with_length(205, self.zone());
                t
            });
        }
        (*v).add(22);
        (*v).add(134);
        expect_true!(a.contains(31), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(31)", 275);
        expect_true!(a.contains(133), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(133)", 276);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 277);
        expect_false_2!(a.contains(134), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(134)", 278);
    }
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_constructor_large_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveConstructorLarge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 256), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestMoveConstructorLargeTest>(TestFactoryImpl::<BitVectorTestMoveConstructorLargeTest>::new_bit_vector_test_move_constructor_large_test())).0).release().cast())
    };
}

impl BitVectorTestMoveConstructorLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveConstructorLargeTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveConstructorLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestMoveConstructorLargeTestVtable {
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
pub struct BitVectorTestMoveAssignLargeTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestMoveAssignLargeTest, base: TestWithZone);

impl BitVectorTestMoveAssignLargeTest {
    pub unsafe fn test_body(&self) {
        rt::local!(v = BitVector::construct_with_length(200, self.zone()));
        (*v).add(31);
        (*v).add(133);
        expect_true!(v.contains(31), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(31)", 285);
        expect_true!(v.contains(133), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(133)", 286);
        expect_false!(v.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(22)", 287);
        expect_false!(v.contains(134), c"../../test/unittests/utils/bit-vector-unittest.cc", c"v.Contains(134)", 288);
        rt::local!(a = BitVector::construct());
        a.assign_move(v);
        expect_true!(a.contains(31), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(31)", 291);
        expect_true!(a.contains(133), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(133)", 292);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 293);
        expect_false!(a.contains(134), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(134)", 294);
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t, BitVector);
            v.assign_move({
                t.construct_with_length(205, self.zone());
                t
            });
        }
        (*v).add(22);
        (*v).add(134);
        expect_true!(a.contains(31), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(31)", 301);
        expect_true!(a.contains(133), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(133)", 302);
        expect_false!(a.contains(22), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(22)", 303);
        expect_false_2!(a.contains(134), c"../../test/unittests/utils/bit-vector-unittest.cc", c"a.Contains(134)", 304);
    }
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_assign_large_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveAssignLarge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    281,
                ))
                .0,
            ),
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                281,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".p(),
                281,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestMoveAssignLargeTest>(
                    TestFactoryImpl::<BitVectorTestMoveAssignLargeTest>::new_bit_vector_test_move_assign_large_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl BitVectorTestMoveAssignLargeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveAssignLargeTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveAssignLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveAssignLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestMoveAssignLargeTestVtable {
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
pub struct BitVectorTestBoundedAddRemoveAndCopyFromTest {
    pub base: TestWithZone,
}

rt::derives!(BitVectorTestBoundedAddRemoveAndCopyFromTest, base: TestWithZone);

impl BitVectorTestBoundedAddRemoveAndCopyFromTest {
    pub unsafe fn test_body(&self) {
        let length: i32 = 250;
        rt::local!(t, [i32; 11]);
        *t.cast::<i32>().m() = 0;
        *t.cast::<i32>().add(1).m() = 1;
        *t.cast::<i32>().add(2).m() = 7;
        *t.cast::<i32>().add(3).m() = 31;
        *t.cast::<i32>().add(4).m() = 32;
        *t.cast::<i32>().add(5).m() = 63;
        *t.cast::<i32>().add(6).m() = 64;
        *t.cast::<i32>().add(7).m() = 65;
        *t.cast::<i32>().add(8).m() = 127;
        *t.cast::<i32>().add(9).m() = 128;
        *t.cast::<i32>().add(10).m() = 190;
        let range = initializer_list::<i32>::of(t.raw());
        for start in rt::values(range.begin(), range.end()) {
            rt::local!(t_2, [i32; 12]);
            *t_2.cast::<i32>().m() = 0;
            *t_2.cast::<i32>().add(1).m() = 1;
            *t_2.cast::<i32>().add(2).m() = 2;
            *t_2.cast::<i32>().add(3).m() = 5;
            *t_2.cast::<i32>().add(4).m() = 31;
            *t_2.cast::<i32>().add(5).m() = 32;
            *t_2.cast::<i32>().add(6).m() = 33;
            *t_2.cast::<i32>().add(7).m() = 63;
            *t_2.cast::<i32>().add(8).m() = 64;
            *t_2.cast::<i32>().add(9).m() = 65;
            *t_2.cast::<i32>().add(10).m() = 128;
            *t_2.cast::<i32>().add(11).m() = 135;
            let range_2 = initializer_list::<i32>::of(t_2.raw());
            for count in rt::values(range_2.begin(), range_2.end()) {
                if start.wrapping_add(count) > length {
                    continue;
                }
                rt::local!(added = BitVector::construct_with_length(length, self.zone()));
                (*added).add_with_count(start, count);
                for i in 0..length {
                    let expected = i >= start && i < start.wrapping_add(count);
                    expect_eq_2!(
                        expected.p(),
                        Ptr::to(&mut added.contains(i)),
                        bool,
                        bool,
                        c"expected",
                        c"added.Contains(i)",
                        c"../../test/unittests/utils/bit-vector-unittest.cc",
                        317
                    );
                }
                rt::local!(removed = BitVector::construct_with_length(length, self.zone()));
                removed.add_all();
                removed.remove_with_count(start, count);
                for i in 0..length {
                    let expected = i < start || i >= start.wrapping_add(count);
                    expect_eq_2!(
                        expected.p(),
                        Ptr::to(&mut removed.contains(i)),
                        bool,
                        bool,
                        c"expected",
                        c"removed.Contains(i)",
                        c"../../test/unittests/utils/bit-vector-unittest.cc",
                        325
                    );
                }
                rt::local!(src = BitVector::construct_with_length(length, self.zone()));
                for i in 0..length {
                    if (i * 7 + 3) % 5 < 2 {
                        (*src).add(i);
                    }
                }
                rt::local!(dst_ones = BitVector::construct_with_length(length, self.zone()));
                dst_ones.add_all();
                dst_ones.copy_from_with_index(src, start, count);
                rt::local!(dst_zeros = BitVector::construct_with_length(length, self.zone()));
                dst_zeros.copy_from_with_index(src, start, count);
                for i in 0..length {
                    if i >= start && i < start.wrapping_add(count) {
                        expect_eq!(
                            Ptr::to(&mut src.contains(i)),
                            Ptr::to(&mut dst_ones.contains(i)),
                            bool,
                            bool,
                            c"src.Contains(i)",
                            c"dst_ones.Contains(i)",
                            c"../../test/unittests/utils/bit-vector-unittest.cc",
                            342
                        );
                        expect_eq_2!(
                            Ptr::to(&mut src.contains(i)),
                            Ptr::to(&mut dst_zeros.contains(i)),
                            bool,
                            bool,
                            c"src.Contains(i)",
                            c"dst_zeros.Contains(i)",
                            c"../../test/unittests/utils/bit-vector-unittest.cc",
                            343
                        );
                    } else {
                        expect_true!(
                            dst_ones.contains(i),
                            c"../../test/unittests/utils/bit-vector-unittest.cc",
                            c"dst_ones.Contains(i)",
                            345
                        );
                        expect_false_2!(
                            dst_zeros.contains(i),
                            c"../../test/unittests/utils/bit-vector-unittest.cc",
                            c"dst_zeros.Contains(i)",
                            346
                        );
                    }
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_bounded_add_remove_and_copy_from_test_test_info() {
    *BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BitVectorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BoundedAddRemoveAndCopyFrom".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 307)).0), get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 307), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".p(), 307), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest>(TestFactoryImpl::<BitVectorTestBoundedAddRemoveAndCopyFromTest>::new_bit_vector_test_bounded_add_remove_and_copy_from_test())).0).release().cast())
    };
}

impl BitVectorTestBoundedAddRemoveAndCopyFromTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestBoundedAddRemoveAndCopyFromTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub delete: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub set_up: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub tear_down: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub test_body: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub setup: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestBoundedAddRemoveAndCopyFromTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BitVectorTestBoundedAddRemoveAndCopyFromTestVtable {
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
